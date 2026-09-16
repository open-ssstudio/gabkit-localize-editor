use lokate_ai::AiStructuredRequest;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const TURN_TIMEOUT: Duration = Duration::from_secs(240);
const STDERR_LINE_LIMIT: usize = 40;

#[derive(Default)]
pub struct CodexAppServerState {
    client: Mutex<Option<CodexAppServerClient>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChatGptAccountStatus {
    pub signed_in: bool,
    pub auth_mode: Option<String>,
    pub email: Option<String>,
    pub plan_type: Option<String>,
    pub requires_openai_auth: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChatGptLoginStart {
    pub login_id: String,
    pub auth_url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AiModelDescriptor {
    pub id: String,
    pub display_name: String,
    pub description: String,
    pub is_default: bool,
    pub input_modalities: Vec<String>,
    pub reasoning_efforts: Vec<String>,
    pub default_reasoning_effort: Option<String>,
}

impl CodexAppServerState {
    pub fn account_status(&self) -> Result<ChatGptAccountStatus, String> {
        self.with_client(|client| client.account_status())
    }

    pub fn login_start(&self) -> Result<ChatGptLoginStart, String> {
        self.with_client(|client| client.login_start())
    }

    pub fn logout(&self) -> Result<(), String> {
        self.with_client(|client| {
            client.request("account/logout", json!({}), REQUEST_TIMEOUT)?;
            Ok(())
        })
    }

    pub fn list_models(&self) -> Result<Vec<AiModelDescriptor>, String> {
        self.with_client(|client| client.list_models())
    }

    pub fn generate(&self, model: &str, request: &AiStructuredRequest) -> Result<String, String> {
        self.with_client(|client| client.generate(model, request))
    }

    fn with_client<T>(
        &self,
        operation: impl FnOnce(&mut CodexAppServerClient) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut guard = self
            .client
            .lock()
            .map_err(|_| "Codex App Server state is unavailable".to_string())?;
        if guard.is_none() {
            *guard = Some(CodexAppServerClient::start()?);
        }
        let result = operation(guard.as_mut().expect("client initialized"));
        if result.is_err()
            && guard
                .as_mut()
                .and_then(|client| client.child.try_wait().ok().flatten())
                .is_some()
        {
            *guard = None;
        }
        result
    }
}

struct CodexAppServerClient {
    child: Child,
    stdin: ChildStdin,
    messages: Receiver<Value>,
    queued: VecDeque<Value>,
    next_id: u64,
    runtime_dir: PathBuf,
    launch_display: String,
    stderr_lines: Arc<Mutex<VecDeque<String>>>,
}

impl CodexAppServerClient {
    fn start() -> Result<Self, String> {
        let codex_home = lokate_codex_home();
        let runtime_dir = codex_home.join("runtime");
        fs::create_dir_all(&runtime_dir)
            .map_err(|err| format!("Failed to create Lokate Codex runtime directory: {err}"))?;
        fs::create_dir_all(&codex_home)
            .map_err(|err| format!("Failed to create Lokate Codex auth directory: {err}"))?;

        let (mut command, launch_display) = codex_command()?;
        command
            .current_dir(&runtime_dir)
            .env("CODEX_HOME", &codex_home)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = command.spawn().map_err(|err| {
            format!(
                "Could not start Codex App Server with `{launch_display}`. Install or update the Codex CLI, or set LOKATE_CODEX_BIN to codex.exe/codex.cmd. {err}"
            )
        })?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "Codex App Server stdin is unavailable".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "Codex App Server stdout is unavailable".to_string())?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| "Codex App Server stderr is unavailable".to_string())?;
        let (sender, messages) = mpsc::channel();
        let stderr_lines = Arc::new(Mutex::new(VecDeque::new()));
        let stderr_capture = Arc::clone(&stderr_lines);
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let message = match line {
                    Ok(line) => serde_json::from_str::<Value>(&line).unwrap_or_else(
                        |err| json!({ "_lokate_protocol_error": format!("{err}: {line}") }),
                    ),
                    Err(err) => json!({ "_lokate_protocol_error": err.to_string() }),
                };
                if sender.send(message).is_err() {
                    break;
                }
            }
        });
        thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                if let Ok(mut lines) = stderr_capture.lock() {
                    lines.push_back(line);
                    while lines.len() > STDERR_LINE_LIMIT {
                        lines.pop_front();
                    }
                }
            }
        });

        let mut client = Self {
            child,
            stdin,
            messages,
            queued: VecDeque::new(),
            next_id: 1,
            runtime_dir,
            launch_display,
            stderr_lines,
        };
        client.request(
            "initialize",
            json!({
                "clientInfo": {
                    "name": "lokate_desktop",
                    "title": "Lokate",
                    "version": env!("CARGO_PKG_VERSION")
                },
                "capabilities": {
                    "optOutNotificationMethods": [
                        "item/agentMessage/delta",
                        "item/reasoning/textDelta",
                        "item/reasoning/summaryTextDelta"
                    ]
                }
            }),
            REQUEST_TIMEOUT,
        )?;
        client.send(json!({ "method": "initialized", "params": {} }))?;
        Ok(client)
    }

    fn account_status(&mut self) -> Result<ChatGptAccountStatus, String> {
        let result = self.request(
            "account/read",
            json!({ "refreshToken": false }),
            REQUEST_TIMEOUT,
        )?;
        let account = result.get("account").filter(|value| !value.is_null());
        let auth_mode = account
            .and_then(|value| value.get("type"))
            .and_then(Value::as_str)
            .map(ToString::to_string);
        Ok(ChatGptAccountStatus {
            signed_in: auth_mode.as_deref() == Some("chatgpt"),
            auth_mode,
            email: account
                .and_then(|value| value.get("email"))
                .and_then(Value::as_str)
                .map(ToString::to_string),
            plan_type: account
                .and_then(|value| value.get("planType"))
                .and_then(Value::as_str)
                .map(ToString::to_string),
            requires_openai_auth: result
                .get("requiresOpenaiAuth")
                .and_then(Value::as_bool)
                .unwrap_or(true),
        })
    }

    fn login_start(&mut self) -> Result<ChatGptLoginStart, String> {
        let result = self.request(
            "account/login/start",
            json!({
                "type": "chatgpt",
                "useHostedLoginSuccessPage": true,
                "appBrand": "chatgpt"
            }),
            REQUEST_TIMEOUT,
        )?;
        Ok(ChatGptLoginStart {
            login_id: required_string(&result, "loginId")?,
            auth_url: required_string(&result, "authUrl")?,
        })
    }

    fn list_models(&mut self) -> Result<Vec<AiModelDescriptor>, String> {
        let status = self.account_status()?;
        if !status.signed_in {
            return Err("Sign in with ChatGPT before refreshing subscription models.".to_string());
        }
        let mut models = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let result = self.request(
                "model/list",
                json!({
                    "cursor": cursor,
                    "limit": 100,
                    "includeHidden": false
                }),
                REQUEST_TIMEOUT,
            )?;
            for model in result
                .get("data")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let id = model
                    .get("model")
                    .or_else(|| model.get("id"))
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                if id.is_empty() {
                    continue;
                }
                let reasoning_efforts = model
                    .get("supportedReasoningEfforts")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|effort| {
                        effort
                            .get("reasoningEffort")
                            .and_then(Value::as_str)
                            .map(ToString::to_string)
                    })
                    .collect();
                let input_modalities = model
                    .get("inputModalities")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(ToString::to_string)
                    .collect();
                models.push(AiModelDescriptor {
                    id: id.clone(),
                    display_name: model
                        .get("displayName")
                        .and_then(Value::as_str)
                        .unwrap_or(&id)
                        .to_string(),
                    description: model
                        .get("description")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    is_default: model
                        .get("isDefault")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    input_modalities,
                    reasoning_efforts,
                    default_reasoning_effort: model
                        .get("defaultReasoningEffort")
                        .and_then(Value::as_str)
                        .map(ToString::to_string),
                });
            }
            cursor = result
                .get("nextCursor")
                .and_then(Value::as_str)
                .map(ToString::to_string);
            if cursor.is_none() {
                break;
            }
        }
        Ok(models)
    }

    fn generate(&mut self, model: &str, request: &AiStructuredRequest) -> Result<String, String> {
        if !self.account_status()?.signed_in {
            return Err("Sign in with ChatGPT before using subscription AI.".to_string());
        }
        let instructions = format!(
            "{}\nYou are embedded in Lokate as a data-only localization service. Do not use tools, inspect files, run commands, browse, or modify the environment. Return only the JSON value required by the supplied output schema.",
            request.instructions
        );
        let thread = self.request(
            "thread/start",
            json!({
                "model": model,
                "cwd": self.runtime_dir.to_string_lossy(),
                "approvalPolicy": "never",
                "sandbox": "read-only",
                "personality": "none",
                "ephemeral": true,
                "baseInstructions": instructions,
                "developerInstructions": "Process only the anonymous localization payload provided by Lokate."
            }),
            REQUEST_TIMEOUT,
        )?;
        let thread_id = thread
            .pointer("/thread/id")
            .and_then(Value::as_str)
            .ok_or_else(|| "Codex App Server did not return a thread id".to_string())?
            .to_string();
        let turn = self.request(
            "turn/start",
            json!({
                "threadId": thread_id,
                "input": [{ "type": "text", "text": request.input }],
                "model": model,
                "approvalPolicy": "never",
                "sandboxPolicy": { "type": "readOnly", "networkAccess": false },
                "personality": "none",
                "outputSchema": request.output_schema
            }),
            REQUEST_TIMEOUT,
        )?;
        let turn_id = turn
            .pointer("/turn/id")
            .and_then(Value::as_str)
            .ok_or_else(|| "Codex App Server did not return a turn id".to_string())?
            .to_string();
        self.wait_for_turn(&thread_id, &turn_id)
    }

    fn wait_for_turn(&mut self, thread_id: &str, turn_id: &str) -> Result<String, String> {
        let mut output = None;
        loop {
            let message = self.recv(TURN_TIMEOUT)?;
            let method = message.get("method").and_then(Value::as_str);
            if method == Some("item/completed")
                && message.pointer("/params/threadId").and_then(Value::as_str) == Some(thread_id)
                && message.pointer("/params/turnId").and_then(Value::as_str) == Some(turn_id)
                && message.pointer("/params/item/type").and_then(Value::as_str)
                    == Some("agentMessage")
            {
                output = message
                    .pointer("/params/item/text")
                    .and_then(Value::as_str)
                    .map(ToString::to_string);
            }
            if method == Some("turn/completed")
                && message.pointer("/params/threadId").and_then(Value::as_str) == Some(thread_id)
                && message.pointer("/params/turn/id").and_then(Value::as_str) == Some(turn_id)
            {
                let status = message
                    .pointer("/params/turn/status")
                    .and_then(Value::as_str)
                    .unwrap_or("failed");
                if status != "completed" {
                    let error = message
                        .pointer("/params/turn/error/message")
                        .and_then(Value::as_str)
                        .unwrap_or("Subscription AI turn did not complete");
                    return Err(error.to_string());
                }
                return output.ok_or_else(|| {
                    "Subscription AI completed without a structured response".to_string()
                });
            }
        }
    }

    fn request(&mut self, method: &str, params: Value, timeout: Duration) -> Result<Value, String> {
        let id = self.next_id;
        self.next_id += 1;
        self.send(json!({ "method": method, "id": id, "params": params }))?;
        let mut deferred = VecDeque::new();
        loop {
            let message = self.recv(timeout)?;
            if message.get("method").is_some() && message.get("id").is_some() {
                self.reject_server_request(&message)?;
                continue;
            }
            if message.get("id").and_then(Value::as_u64) != Some(id) {
                if matches!(
                    message.get("method").and_then(Value::as_str),
                    Some("item/completed" | "turn/completed")
                ) {
                    deferred.push_back(message);
                }
                continue;
            }
            if let Some(error) = message.get("error") {
                return Err(format_protocol_error(method, error));
            }
            self.queued.extend(deferred);
            return message
                .get("result")
                .cloned()
                .ok_or_else(|| format!("Codex App Server returned no result for {method}"));
        }
    }

    fn recv(&mut self, timeout: Duration) -> Result<Value, String> {
        if let Some(message) = self.queued.pop_front() {
            return Ok(message);
        }
        let message = match self.messages.recv_timeout(timeout) {
            Ok(message) => message,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                return Err(format!(
                    "Codex App Server did not respond within {} seconds while running `{}`.",
                    timeout.as_secs(),
                    self.launch_display
                ));
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err(self.closed_process_error());
            }
        };
        if let Some(error) = message
            .get("_lokate_protocol_error")
            .and_then(Value::as_str)
        {
            return Err(format!("Invalid Codex App Server message: {error}"));
        }
        Ok(message)
    }

    fn closed_process_error(&mut self) -> String {
        let status = self
            .child
            .try_wait()
            .ok()
            .flatten()
            .map(|value| value.to_string())
            .unwrap_or_else(|| "unknown exit status".to_string());
        let stderr = self
            .stderr_lines
            .lock()
            .ok()
            .map(|lines| lines.iter().cloned().collect::<Vec<_>>().join(" | "))
            .unwrap_or_default();
        let detail = if stderr.trim().is_empty() {
            "No startup diagnostics were written to stderr.".to_string()
        } else {
            format!("Codex reported: {stderr}")
        };
        format!(
            "Codex App Server exited before responding ({status}) while running `{}`. {detail} Install or update the Codex CLI, or set LOKATE_CODEX_BIN to the full path of codex.exe/codex.cmd.",
            self.launch_display
        )
    }

    fn reject_server_request(&mut self, message: &Value) -> Result<(), String> {
        let Some(id) = message.get("id").cloned() else {
            return Ok(());
        };
        self.send(json!({
            "id": id,
            "error": {
                "code": -32601,
                "message": "Lokate subscription turns do not allow tools or approval requests."
            }
        }))
    }

    fn send(&mut self, message: Value) -> Result<(), String> {
        serde_json::to_writer(&mut self.stdin, &message)
            .map_err(|err| format!("Failed to encode Codex App Server request: {err}"))?;
        self.stdin
            .write_all(b"\n")
            .and_then(|_| self.stdin.flush())
            .map_err(|err| format!("Failed to send Codex App Server request: {err}"))
    }
}

impl Drop for CodexAppServerClient {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn required_string(value: &Value, name: &str) -> Result<String, String> {
    value
        .get(name)
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .ok_or_else(|| format!("Codex App Server response is missing {name}"))
}

fn format_protocol_error(method: &str, error: &Value) -> String {
    let message = error
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("unknown error");
    format!("Codex App Server {method} failed: {message}")
}

fn lokate_codex_home() -> PathBuf {
    if let Some(path) = std::env::var_os("LOKATE_CODEX_HOME") {
        return PathBuf::from(path);
    }
    if let Some(path) = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("APPDATA")) {
        return PathBuf::from(path).join("Lokate").join("codex");
    }
    if let Some(path) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(path).join("lokate").join("codex");
    }
    std::env::temp_dir().join("lokate").join("codex")
}

fn codex_command() -> Result<(Command, String), String> {
    let executable = resolve_codex_executable()?;
    let display = format!(
        "{} app-server --listen stdio://",
        executable.to_string_lossy()
    );
    #[cfg(windows)]
    {
        if executable
            .extension()
            .and_then(|value| value.to_str())
            .is_some_and(|value| value.eq_ignore_ascii_case("cmd"))
            || executable
                .extension()
                .and_then(|value| value.to_str())
                .is_some_and(|value| value.eq_ignore_ascii_case("bat"))
        {
            let mut command = Command::new("cmd.exe");
            let invocation = format!(
                "\"{}\" app-server --listen stdio://",
                executable.to_string_lossy()
            );
            command.args(["/D", "/S", "/C", &invocation]);
            return Ok((command, display));
        }
        let mut command = Command::new(executable);
        command.args(["app-server", "--listen", "stdio://"]);
        Ok((command, display))
    }
    #[cfg(not(windows))]
    {
        let mut command = Command::new(executable);
        command.args(["app-server", "--listen", "stdio://"]);
        Ok((command, display))
    }
}

fn resolve_codex_executable() -> Result<PathBuf, String> {
    if let Some(configured) = std::env::var_os("LOKATE_CODEX_BIN") {
        let path = PathBuf::from(configured);
        if path.as_os_str().is_empty() {
            return Err("LOKATE_CODEX_BIN is empty.".to_string());
        }
        if path.components().count() > 1 && !path.is_file() {
            return Err(format!(
                "LOKATE_CODEX_BIN does not point to a file: {}",
                path.to_string_lossy()
            ));
        }
        return Ok(path);
    }

    #[cfg(windows)]
    {
        if let Some(app_data) = std::env::var_os("APPDATA").map(PathBuf::from) {
            let native = match std::env::consts::ARCH {
                "aarch64" => app_data.join(
                    "npm/node_modules/@openai/codex/node_modules/@openai/codex-win32-arm64/vendor/aarch64-pc-windows-msvc/bin/codex.exe",
                ),
                _ => app_data.join(
                    "npm/node_modules/@openai/codex/node_modules/@openai/codex-win32-x64/vendor/x86_64-pc-windows-msvc/bin/codex.exe",
                ),
            };
            if native.is_file() {
                return Ok(native);
            }
            let npm_command = app_data.join("npm/codex.cmd");
            if npm_command.is_file() {
                return Ok(npm_command);
            }
        }
        if let Some(path) = find_command_on_path(&["codex.exe", "codex.cmd", "codex.bat"]) {
            return Ok(path);
        }
        Err(
            "Could not find Codex. Install the Codex CLI or set LOKATE_CODEX_BIN to the full path of codex.exe/codex.cmd."
                .to_string(),
        )
    }
    #[cfg(not(windows))]
    {
        Ok(find_command_on_path(&["codex"]).unwrap_or_else(|| PathBuf::from("codex")))
    }
}

fn find_command_on_path(names: &[&str]) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(&path) {
        for name in names {
            let candidate = directory.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_protocol_errors() {
        let message = format_protocol_error("model/list", &json!({ "message": "signed out" }));
        assert_eq!(
            message,
            "Codex App Server model/list failed: signed out".to_string()
        );
    }

    #[test]
    fn configured_codex_home_wins() {
        let previous = std::env::var_os("LOKATE_CODEX_HOME");
        std::env::set_var("LOKATE_CODEX_HOME", "C:/lokate-test-codex");
        assert_eq!(lokate_codex_home(), PathBuf::from("C:/lokate-test-codex"));
        if let Some(previous) = previous {
            std::env::set_var("LOKATE_CODEX_HOME", previous);
        } else {
            std::env::remove_var("LOKATE_CODEX_HOME");
        }
    }
}
