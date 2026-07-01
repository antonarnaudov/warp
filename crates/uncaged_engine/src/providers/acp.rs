//! Experimental CLI-agent bridge over the Agent Client Protocol (ACP).
//!
//! This spawns a local CLI agent the user already pays for (e.g. a
//! Claude/Gemini ACP binary) and bridges its streamed text into Agent Mode.
//!
//! IMPORTANT, and documented honestly: an ACP agent runs *its own* tool loop in
//! its *own* process, so this path does NOT drive Warp's native client-side
//! tools / permission UI — it surfaces the agent's text output. For the full
//! native Agent Mode experience powered by your own model, use the Anthropic or
//! OpenAI-compatible providers. ACP method/shape details vary by agent and
//! protocol version; treat this as a starting point to adapt per agent.

use futures::StreamExt as _;
use futures::channel::mpsc;
use futures::stream::BoxStream;
use serde_json::Value;
use serde_json::json;
use tokio::io::AsyncBufReadExt as _;
use tokio::io::AsyncWriteExt as _;
use tokio::io::BufReader;
use tokio::process::Command;

use super::Provider;
use super::ProviderEvent;
use crate::model::Conversation;
use crate::model::NeutralMsg;

#[derive(Clone)]
pub struct AcpProvider {
    pub command: Vec<String>,
}

impl Provider for AcpProvider {
    fn stream(&self, conversation: Conversation) -> BoxStream<'static, ProviderEvent> {
        let (tx, rx) = mpsc::unbounded();
        let provider = self.clone();
        tokio::spawn(async move {
            if let Err(err) = provider.run(conversation, &tx).await {
                let _ = tx.unbounded_send(ProviderEvent::Error(err.to_string()));
            }
        });
        rx.boxed()
    }
}

impl AcpProvider {
    async fn run(
        &self,
        conversation: Conversation,
        tx: &mpsc::UnboundedSender<ProviderEvent>,
    ) -> anyhow::Result<()> {
        let Some((program, args)) = self.command.split_first() else {
            anyhow::bail!("ACP provider has no command configured");
        };

        let mut child = Command::new(program)
            .args(args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()?;

        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| anyhow::anyhow!("no stdin"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| anyhow::anyhow!("no stdout"))?;
        let mut lines = BufReader::new(stdout).lines();

        // Minimal ACP handshake: initialize -> session/new -> session/prompt.
        send(&mut stdin, 1, "initialize", json!({ "protocolVersion": 1 })).await?;
        let init = read_result(&mut lines, 1, tx).await?;
        let _ = init; // capabilities ignored for the text bridge

        send(&mut stdin, 2, "session/new", json!({ "cwd": "." })).await?;
        let session = read_result(&mut lines, 2, tx).await?;
        let session_id = session
            .get("sessionId")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();

        let prompt_text = latest_user_text(&conversation);
        send(
            &mut stdin,
            3,
            "session/prompt",
            json!({
                "sessionId": session_id,
                "prompt": [{ "type": "text", "text": prompt_text }],
            }),
        )
        .await?;

        // Read until the prompt's response arrives, forwarding text chunks.
        read_result(&mut lines, 3, tx).await?;
        let _ = tx.unbounded_send(ProviderEvent::Done);
        let _ = child.start_kill();
        Ok(())
    }
}

/// Write one JSON-RPC request line to the agent's stdin.
async fn send(
    stdin: &mut tokio::process::ChildStdin,
    id: u64,
    method: &str,
    params: Value,
) -> anyhow::Result<()> {
    let line = serde_json::to_string(&json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": method,
        "params": params,
    }))?;
    stdin.write_all(line.as_bytes()).await?;
    stdin.write_all(b"\n").await?;
    stdin.flush().await?;
    Ok(())
}

/// Read lines until the JSON-RPC response with `id` arrives, forwarding any
/// `session/update` text chunks to the event stream along the way.
async fn read_result(
    lines: &mut tokio::io::Lines<BufReader<tokio::process::ChildStdout>>,
    id: u64,
    tx: &mpsc::UnboundedSender<ProviderEvent>,
) -> anyhow::Result<Value> {
    while let Some(line) = lines.next_line().await? {
        if line.trim().is_empty() {
            continue;
        }
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            continue;
        };

        // Notification: streamed agent output.
        if message.get("method").and_then(Value::as_str) == Some("session/update") {
            if let Some(text) = extract_chunk_text(&message) {
                let _ = tx.unbounded_send(ProviderEvent::TextDelta(text));
            }
            continue;
        }

        // Response to one of our requests.
        if message.get("id").and_then(Value::as_u64) == Some(id) {
            if let Some(error) = message.get("error") {
                let msg = error
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("ACP error");
                anyhow::bail!("{msg}");
            }
            return Ok(message.get("result").cloned().unwrap_or(Value::Null));
        }
    }
    anyhow::bail!("ACP agent closed the stream before responding");
}

fn extract_chunk_text(message: &Value) -> Option<String> {
    let update = message.get("params")?.get("update")?;
    let kind = update.get("sessionUpdate").and_then(Value::as_str)?;
    if kind != "agent_message_chunk" {
        return None;
    }
    let text = update.get("content")?.get("text")?.as_str()?;
    Some(text.to_string())
}

fn latest_user_text(conversation: &Conversation) -> String {
    conversation
        .messages
        .iter()
        .rev()
        .find_map(|m| match m {
            NeutralMsg::User(text) => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_default()
}
