//! Live end-to-end tests against a local model.
//!
//! These are `#[ignore]`d because they require a running OpenAI-compatible
//! server (e.g. LM Studio at 127.0.0.1:1234 with a tool-capable coding model).
//! Run explicitly:
//!
//! ```text
//! cargo test -p uncaged_engine --  --ignored --nocapture live
//! ```
//!
//! They exercise the *whole* engine — request parsing, system prompt + tool
//! schema authoring, the OpenAI-compatible provider (streaming + tool-call
//! accumulation), and the ResponseEvent wire mapping — against a real model.

use futures::StreamExt as _;

use crate::config::ProviderConfig;
use crate::config::UncagedConfig;
use crate::proto::api;

const BASE_URL: &str = "http://127.0.0.1:1234/v1";
const MODEL: &str = "qwen3-coder-30b-a3b-instruct-mlx";

fn lmstudio_config() -> UncagedConfig {
    UncagedConfig {
        enabled: true,
        provider: ProviderConfig::OpenAiCompatible {
            base_url: BASE_URL.to_string(),
            api_key: None,
            model: MODEL.to_string(),
            max_tokens: 512,
            label: Some("lmstudio".to_string()),
        },
    }
}

/// Build a minimal request: an empty task (so the reply attaches to it) plus a
/// user turn whose completion needs a shell command.
fn request_with_user(query: &str, tools: Vec<api::ToolType>) -> api::Request {
    api::Request {
        task_context: Some(api::request::TaskContext {
            tasks: vec![api::Task {
                id: "task-live".into(),
                ..Default::default()
            }],
            ..Default::default()
        }),
        input: Some(api::request::Input {
            r#type: Some(api::request::input::Type::UserInputs(
                api::request::input::UserInputs {
                    inputs: vec![api::request::input::user_inputs::UserInput {
                        input: Some(
                            api::request::input::user_inputs::user_input::Input::UserQuery(
                                api::request::input::UserQuery {
                                    query: query.to_string(),
                                    ..Default::default()
                                },
                            ),
                        ),
                    }],
                    ..Default::default()
                },
            )),
            ..Default::default()
        }),
        settings: Some(api::request::Settings {
            supported_tools: tools.into_iter().map(|t| t as i32).collect(),
            ..Default::default()
        }),
        metadata: Some(api::request::Metadata {
            conversation_id: "conv-live".into(),
            ..Default::default()
        }),
        ..Default::default()
    }
}

struct Collected {
    saw_init: bool,
    saw_finished_done: bool,
    shell_commands: Vec<String>,
    text: String,
}

async fn run(config: &UncagedConfig, request: &api::Request) -> Collected {
    let mut stream = crate::engine::run_turn(config, request);
    let mut c = Collected {
        saw_init: false,
        saw_finished_done: false,
        shell_commands: Vec::new(),
        text: String::new(),
    };
    while let Some(item) = stream.next().await {
        let event = item.expect("engine yielded an error");
        match event.r#type {
            Some(api::response_event::Type::Init(_)) => c.saw_init = true,
            Some(api::response_event::Type::Finished(f)) => {
                if matches!(
                    f.reason,
                    Some(api::response_event::stream_finished::Reason::Done(_))
                ) {
                    c.saw_finished_done = true;
                }
            }
            Some(api::response_event::Type::ClientActions(actions)) => {
                for action in actions.actions {
                    match action.action {
                        Some(api::client_action::Action::AddMessagesToTask(add)) => {
                            for m in add.messages {
                                collect_message(m, &mut c);
                            }
                        }
                        Some(api::client_action::Action::AppendToMessageContent(app)) => {
                            if let Some(m) = app.message {
                                collect_message(m, &mut c);
                            }
                        }
                        _ => {}
                    }
                }
            }
            None => {}
        }
    }
    c
}

fn collect_message(m: api::Message, c: &mut Collected) {
    match m.message {
        Some(api::message::Message::ToolCall(tc)) => {
            if let Some(api::message::tool_call::Tool::RunShellCommand(cmd)) = tc.tool {
                c.shell_commands.push(cmd.command);
            }
        }
        Some(api::message::Message::AgentOutput(a)) => c.text.push_str(&a.text),
        _ => {}
    }
}

#[tokio::test]
#[ignore = "requires LM Studio (qwen3-coder) at 127.0.0.1:1234"]
async fn live_engine_emits_native_shell_tool_call() {
    let config = lmstudio_config();
    let request = request_with_user(
        "List the files in the current directory using a shell command.",
        vec![api::ToolType::RunShellCommand],
    );
    let c = run(&config, &request).await;
    eprintln!(
        "[live] init={} done={} shell_commands={:?} text={:?}",
        c.saw_init, c.saw_finished_done, c.shell_commands, c.text
    );
    assert!(c.saw_init, "engine must emit StreamInit");
    assert!(c.saw_finished_done, "engine must finish with Done");
    assert!(
        !c.shell_commands.is_empty(),
        "qwen3-coder should emit a run_shell_command tool call; got text instead: {:?}",
        c.text
    );
    assert!(
        c.shell_commands.iter().any(|cmd| cmd.contains("ls")),
        "expected an ls-like command, got {:?}",
        c.shell_commands
    );
}

#[tokio::test]
#[ignore = "requires LM Studio (qwen3-coder) at 127.0.0.1:1234"]
async fn live_engine_streams_plain_text() {
    let config = lmstudio_config();
    // No tools offered -> the model should just answer in prose (validates the
    // text streaming path: AddMessagesToTask + AppendToMessageContent deltas).
    let request = request_with_user("Say the single word: uncaged", vec![]);
    let c = run(&config, &request).await;
    eprintln!(
        "[live] init={} done={} text={:?}",
        c.saw_init, c.saw_finished_done, c.text
    );
    assert!(c.saw_init && c.saw_finished_done);
    assert!(!c.text.trim().is_empty(), "expected streamed prose");
}
