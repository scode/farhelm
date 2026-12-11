//! The fake ACP agent: a deterministic stand-in for a directly integrated
//! agent (Antigravity (ACP), `agy acp`), speaking the Agent Client Protocol
//! version 1 (JSON-RPC 2.0, one JSON message per line) on stdin and stdout.
//!
//! Why it exists: the direct agent runtime's end-to-end tests must run
//! without vendor auth, tokens or nondeterminism, and must be able to make
//! the agent do each thing the runtime handles (a permission request, a
//! slow turn, a crash) on cue.
//!
//! ## How a test drives it
//!
//! Startup behavior comes from flags ([`Options`]). Each turn's behavior
//! comes from the prompt itself: every line of the prompt's text is one
//! directive, run in order, so a test scripts a turn by what it sends:
//!
//! | Directive | What the agent does |
//! | --- | --- |
//! | `text <words>` | streams `<words>` as reply text |
//! | `think <words>` | streams `<words>` as a thought |
//! | `edit <path>` | an `edit` tool call on `<path>` with a diff, completed |
//! | `run <command>` | an `execute` tool call left running until the turn ends |
//! | `plan <a>;<b>;...` | a plan with those entries, the first in progress |
//! | `ask <title>` | asks permission (`allow`, `always`, `reject`), waits for the answer, then says `chose <optionId>` or `cancelled` |
//! | `slow <ms>` | works for `<ms>` milliseconds, sending a `.` every 100 ms; a cancel ends the turn as cancelled |
//! | `mode <id>` | reports a switch to mode `<id>` |
//! | `unknown` | sends an update kind no client knows |
//! | `flood <n>` | streams `<n>` reply chunks of 1 KiB |
//! | `noise <n>` | prints `<n>` lines of 1 KiB on stdout that are not protocol messages |
//! | `stderr <words>` | writes `<words>` to stderr |
//! | `close-stdout` | closes stdout and keeps running until stdin ends |
//! | `crash <code>` | exits with `<code>` at once |
//! | `await <path>` | waits, silently, until `<path>` exists; a cancel ends the turn as cancelled |
//! | `touch <path>` | creates `<path>` once every directive before it is done |
//!
//! `await` and `touch` let a test order the agent's output against things
//! only the test sees: a supervisor being stopped before the agent floods
//! its output, and started again only once the flood is written.
//!
//! A prompt with no directive line is answered `echo: <prompt>`. Every turn
//! ends with stop reason `end_turn` unless a directive says otherwise.
//!
//! `--hold-start-while <path>` holds the answer to `initialize` while
//! `<path>` exists, so a test can act while the runtime is still starting.
//!
//! The agent also answers `session/set_mode` and `session/set_config_option`
//! by reporting the new value (mode and config echo), replays a short
//! history on `session/load`, and logs every message it receives, one per
//! line, to `--log` when given, so a test can assert on exactly what the
//! client sent (the `_meta`, the order of the launch's settings).
//!
//! A second `session/new` in the same process is a `/clear`: it answers a
//! new id, `<session-id>-2` (then `-3`, ...), and the new conversation
//! starts in the default mode, model and thought level, as a real agent's
//! fresh session does, so a test sees whether the client set them again.

use std::io::{BufRead as _, Write as _};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use anyhow::Context as _;
use serde_json::{Value, json};

/// Startup behavior.
#[derive(Debug, Clone, clap::Args)]
pub struct Options {
    /// Do not advertise `session/load`.
    #[arg(long)]
    pub no_load: bool,
    /// Do not advertise `session/resume`.
    #[arg(long)]
    pub no_resume: bool,
    /// Lines of non-protocol output to print on stdout before anything else,
    /// as a login shell's banner would.
    #[arg(long, default_value_t = 0)]
    pub noise: u32,
    /// Exit with this status before reading anything, after writing a line
    /// to stderr: an agent that never starts.
    #[arg(long)]
    pub exit_at_start: Option<i32>,
    /// Append every message received to this file, one per line.
    #[arg(long)]
    pub log: Option<std::path::PathBuf>,
    /// The session id `session/new` answers with.
    #[arg(long, default_value = "fake-session-1")]
    pub session_id: String,
    /// Before answering `initialize`, wait for as long as this file exists
    /// (checked every 50 ms): a test holds the agent's startup to act while
    /// the runtime is still starting (attach before a `session/load`
    /// replay), and lets it go by removing the file. A file that does not
    /// exist holds nothing, so the same launch runs freely until the test
    /// creates it.
    #[arg(long)]
    pub hold_start_while: Option<std::path::PathBuf>,
}

/// The words that start a directive line (module docs).
const DIRECTIVES: &[&str] = &[
    "text",
    "think",
    "edit",
    "run",
    "plan",
    "ask",
    "slow",
    "mode",
    "unknown",
    "flood",
    "noise",
    "stderr",
    "close-stdout",
    "crash",
    "await",
    "touch",
];

/// One received message, or the end of stdin.
type Incoming = Option<Value>;

/// The agent's state across turns.
struct Agent {
    options: Options,
    incoming: mpsc::Receiver<Incoming>,
    log: Option<std::fs::File>,
    session: Option<String>,
    mode: String,
    model: String,
    thought: String,
    /// How many `session/new` requests were answered: the first names the
    /// conversation `--session-id`, each later one (a `/clear`) a fresh one.
    sessions_opened: u32,
    next_request: u64,
    /// The client's stdin ended.
    ended: bool,
}

/// Run the fake ACP agent until stdin ends.
pub fn run(options: Options) -> anyhow::Result<()> {
    if let Some(code) = options.exit_at_start {
        eprintln!("fake-acp: exiting at start with {code}");
        std::process::exit(code);
    }
    for index in 0..options.noise {
        write_raw(&format!("fake-acp banner line {index}"))?;
    }
    let (sender, incoming) = mpsc::channel();
    std::thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            let Ok(line) = line else { break };
            if line.trim().is_empty() {
                continue;
            }
            let value = serde_json::from_str(&line).unwrap_or(Value::Null);
            if sender.send(Some(value)).is_err() {
                return;
            }
        }
        let _ = sender.send(None);
    });
    let log = match &options.log {
        Some(path) => Some(
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .with_context(|| format!("opening {}", path.display()))?,
        ),
        None => None,
    };
    let mut agent = Agent {
        options,
        incoming,
        log,
        session: None,
        mode: "default".to_string(),
        model: "flash".to_string(),
        thought: "low".to_string(),
        sessions_opened: 0,
        next_request: 0,
        ended: false,
    };
    while let Some(message) = agent.receive(None)? {
        agent.handle(message)?;
    }
    Ok(())
}

/// Write one line to stdout, whole, and flush it.
fn write_raw(line: &str) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(line.as_bytes())?;
    stdout.write_all(b"\n")?;
    stdout.flush()?;
    Ok(())
}

fn send(message: &Value) -> anyhow::Result<()> {
    write_raw(&serde_json::to_string(message)?)
}

impl Agent {
    /// The next message, waiting at most `timeout` (forever when `None`).
    /// `Ok(None)` at the end of stdin or the timeout.
    fn receive(&mut self, timeout: Option<Duration>) -> anyhow::Result<Option<Value>> {
        if self.ended {
            return Ok(None);
        }
        let message = match timeout {
            None => self.incoming.recv().ok().flatten(),
            Some(timeout) => match self.incoming.recv_timeout(timeout) {
                Ok(message) => {
                    if message.is_none() {
                        self.ended = true;
                    }
                    message
                }
                Err(mpsc::RecvTimeoutError::Timeout) => return Ok(None),
                Err(mpsc::RecvTimeoutError::Disconnected) => None,
            },
        };
        if message.is_none() {
            self.ended = true;
        }
        if let (Some(message), Some(log)) = (&message, self.log.as_mut()) {
            writeln!(log, "{message}")?;
        }
        Ok(message)
    }

    fn reply(&self, id: &Value, result: Value) -> anyhow::Result<()> {
        send(&json!({ "jsonrpc": "2.0", "id": id, "result": result }))
    }

    fn update(&self, update: Value) -> anyhow::Result<()> {
        send(&json!({ "jsonrpc": "2.0", "method": "session/update",
                      "params": { "sessionId": self.session, "update": update } }))
    }

    fn say(&self, text: &str) -> anyhow::Result<()> {
        self.update(json!({ "sessionUpdate": "agent_message_chunk",
                            "content": { "type": "text", "text": text } }))
    }

    fn modes(&self) -> Value {
        json!({ "currentModeId": self.mode, "availableModes": [
            { "id": "default", "name": "Default" },
            { "id": "auto", "name": "Auto", "description": "Asks before acting" },
            { "id": "yolo", "name": "Bypass permissions" } ] })
    }

    fn config(&self) -> Value {
        json!([
            { "id": "model", "name": "Model", "category": "model", "currentValue": self.model,
              "options": [ { "value": "flash", "name": "Flash" }, { "value": "pro", "name": "Pro" } ] },
            { "id": "thinking", "name": "Thinking", "category": "thought_level",
              "currentValue": self.thought,
              "options": [ { "value": "low", "name": "Low" }, { "value": "high", "name": "High" } ] },
        ])
    }

    /// Handle one message outside a turn's own waits.
    fn handle(&mut self, message: Value) -> anyhow::Result<()> {
        let id = message.get("id").cloned().unwrap_or(Value::Null);
        let method = message.get("method").and_then(Value::as_str).unwrap_or("");
        let params = message.get("params").cloned().unwrap_or(Value::Null);
        match method {
            "initialize" => {
                if let Some(gate) = &self.options.hold_start_while {
                    while gate.exists() {
                        std::thread::sleep(Duration::from_millis(50));
                    }
                }
                let mut session_capabilities = json!({});
                if !self.options.no_resume {
                    session_capabilities["resume"] = json!({});
                }
                self.reply(
                    &id,
                    json!({ "protocolVersion": 1, "agentCapabilities": {
                    "loadSession": !self.options.no_load,
                    "sessionCapabilities": session_capabilities } }),
                )
            }
            "session/new" => {
                self.sessions_opened += 1;
                self.session = Some(match self.sessions_opened {
                    1 => self.options.session_id.clone(),
                    n => format!("{}-{n}", self.options.session_id),
                });
                // A fresh conversation keeps none of the last one's
                // settings (module docs).
                self.mode = "default".to_string();
                self.model = "flash".to_string();
                self.thought = "low".to_string();
                self.reply(
                    &id,
                    json!({ "sessionId": self.session, "modes": self.modes(),
                                        "configOptions": self.config() }),
                )
            }
            "session/load" | "session/resume" => {
                self.session = params
                    .get("sessionId")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                if method == "session/load" {
                    self.update(json!({ "sessionUpdate": "user_message_chunk",
                                        "content": { "type": "text", "text": "earlier prompt" } }))?;
                    self.say("earlier reply")?;
                }
                self.reply(
                    &id,
                    json!({ "modes": self.modes(), "configOptions": self.config() }),
                )
            }
            "session/set_mode" => {
                self.mode = params["modeId"].as_str().unwrap_or("default").to_string();
                self.reply(&id, json!({}))?;
                self.update(
                    json!({ "sessionUpdate": "current_mode_update", "currentModeId": self.mode }),
                )
            }
            "session/set_config_option" => {
                let value = params["value"].as_str().unwrap_or("").to_string();
                match params["configId"].as_str() {
                    Some("model") => self.model = value,
                    Some("thinking") => self.thought = value,
                    _ => {}
                }
                self.reply(&id, json!({ "configOptions": self.config() }))
            }
            "session/prompt" => self.turn(&id, &params),
            "session/cancel" => Ok(()),
            _ if !id.is_null() && method.is_empty() => Ok(()),
            _ if !id.is_null() => send(&json!({ "jsonrpc": "2.0", "id": id,
                "error": { "code": -32601, "message": "method not found" } })),
            _ => Ok(()),
        }
    }

    /// Run one prompt's directives, then answer the prompt.
    fn turn(&mut self, id: &Value, params: &Value) -> anyhow::Result<()> {
        let text: String = params["prompt"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|block| block.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n");
        let mut stop = "end_turn";
        let directed = text.lines().any(|line| {
            let word = line.trim().split(' ').next().unwrap_or("");
            DIRECTIVES.contains(&word)
        });
        let mut running = Vec::new();
        for line in text.lines() {
            let (word, rest) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
            match word {
                "text" => self.say(rest)?,
                "think" => self.update(json!({ "sessionUpdate": "agent_thought_chunk",
                                               "content": { "type": "text", "text": rest } }))?,
                "edit" => {
                    let call = self.call_id();
                    self.update(json!({ "sessionUpdate": "tool_call", "toolCallId": call,
                        "title": format!("Edit {rest}"), "kind": "edit", "status": "in_progress",
                        "locations": [ { "path": rest, "line": 1 } ],
                        "content": [ { "type": "diff", "path": rest,
                                       "oldText": "old line", "newText": "new line" } ] }))?;
                    self.update(
                        json!({ "sessionUpdate": "tool_call_update", "toolCallId": call,
                                        "status": "completed" }),
                    )?;
                }
                "run" => {
                    let call = self.call_id();
                    self.update(json!({ "sessionUpdate": "tool_call", "toolCallId": call,
                        "title": rest, "kind": "execute", "status": "in_progress" }))?;
                    running.push(call);
                }
                "plan" => {
                    let entries: Vec<Value> = rest
                        .split(';')
                        .enumerate()
                        .map(|(index, entry)| {
                            json!({ "content": entry.trim(), "priority": "medium",
                            "status": if index == 0 { "in_progress" } else { "pending" } })
                        })
                        .collect();
                    self.update(json!({ "sessionUpdate": "plan", "entries": entries }))?;
                }
                "ask" => match self.ask(rest)? {
                    Some(option) => self.say(&format!("chose {option}"))?,
                    None => {
                        self.say("cancelled")?;
                        stop = "cancelled";
                        break;
                    }
                },
                "slow" => {
                    let millis = rest.trim().parse().unwrap_or(1000);
                    if !self.work(Duration::from_millis(millis))? {
                        stop = "cancelled";
                        break;
                    }
                }
                "mode" => {
                    self.mode = rest.trim().to_string();
                    self.update(json!({ "sessionUpdate": "current_mode_update", "currentModeId": self.mode }))?;
                }
                "unknown" => {
                    self.update(json!({ "sessionUpdate": "fake_future_update", "x": 1 }))?
                }
                "flood" => {
                    let chunk = "x".repeat(1024);
                    for _ in 0..rest.trim().parse::<u32>().unwrap_or(1) {
                        self.say(&chunk)?;
                    }
                }
                "noise" => {
                    // Output the client skips: it fills the host's journal
                    // without filling the client's transcript.
                    let line = "#".repeat(1024);
                    for _ in 0..rest.trim().parse::<u32>().unwrap_or(1) {
                        write_raw(&line)?;
                    }
                }
                "stderr" => {
                    eprintln!("{rest}");
                }
                "close-stdout" => {
                    // SAFETY: closing this process's own stdout descriptor;
                    // nothing writes to it afterwards.
                    unsafe { libc::close(1) };
                    while self.receive(None)?.is_some() {}
                    std::process::exit(0);
                }
                "crash" => std::process::exit(rest.trim().parse().unwrap_or(1)),
                "await" => {
                    if !self.await_path(std::path::Path::new(rest.trim()))? {
                        stop = "cancelled";
                        break;
                    }
                }
                "touch" => {
                    std::fs::write(rest.trim(), b"")
                        .with_context(|| format!("touching {}", rest.trim()))?;
                }
                // Not a directive: a line of an ordinary prompt.
                _ => {}
            }
        }
        if !directed {
            self.say(&format!("echo: {text}"))?;
        }
        for call in running {
            self.update(
                json!({ "sessionUpdate": "tool_call_update", "toolCallId": call,
                                "status": "completed" }),
            )?;
        }
        self.reply(id, json!({ "stopReason": stop }))
    }

    fn call_id(&mut self) -> String {
        self.next_request += 1;
        format!("call-{}", self.next_request)
    }

    /// Ask for permission and wait for the answer: the chosen option, or
    /// `None` when the client cancelled. Other messages meanwhile are
    /// handled as usual; a cancel is answered by the client's own
    /// `cancelled` reply to the request, as ACP requires.
    fn ask(&mut self, title: &str) -> anyhow::Result<Option<String>> {
        self.next_request += 1;
        let request = format!("perm-{}", self.next_request);
        send(
            &json!({ "jsonrpc": "2.0", "id": request, "method": "session/request_permission",
            "params": { "sessionId": self.session,
                "toolCall": { "toolCallId": format!("call-{}", self.next_request), "title": title },
                "options": [
                    { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
                    { "optionId": "always", "name": "Always allow", "kind": "allow_always" },
                    { "optionId": "reject", "name": "Reject", "kind": "reject_once" } ] } }),
        )?;
        loop {
            let Some(message) = self.receive(None)? else {
                return Ok(None);
            };
            if message.get("id").and_then(Value::as_str) == Some(request.as_str())
                && message.get("method").is_none()
            {
                let outcome = &message["result"]["outcome"];
                return Ok(match outcome["outcome"].as_str() {
                    Some("selected") => outcome["optionId"].as_str().map(str::to_string),
                    _ => None,
                });
            }
            self.handle(message)?;
        }
    }

    /// Wait until `path` exists, handling other messages meanwhile: `true`
    /// once it does, `false` when the client cancelled the turn or stdin
    /// ended. Polls every 50 ms and prints nothing, unlike `slow`.
    fn await_path(&mut self, path: &std::path::Path) -> anyhow::Result<bool> {
        loop {
            if path.exists() {
                return Ok(true);
            }
            match self.receive(Some(Duration::from_millis(50)))? {
                Some(message) if message["method"] == "session/cancel" => return Ok(false),
                Some(message) => self.handle(message)?,
                None if self.ended => return Ok(false),
                None => {}
            }
        }
    }

    /// Work for `duration`, a `.` every 100 ms, handling other messages
    /// meanwhile (`slow`). `false` when a cancel arrived first or stdin
    /// ended.
    fn work(&mut self, duration: Duration) -> anyhow::Result<bool> {
        let end = Instant::now() + duration;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(true);
            }
            match self.receive(Some(left.min(Duration::from_millis(100))))? {
                Some(message) if message["method"] == "session/cancel" => return Ok(false),
                Some(message) => self.handle(message)?,
                None if self.ended => return Ok(false),
                None => self.say(".")?,
            }
        }
    }
}
