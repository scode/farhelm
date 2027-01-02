//! The fake ACP agent: a deterministic stand-in for a directly integrated
//! agent (Antigravity (Farhelm), `agy acp`), speaking the Agent Client Protocol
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
//! | `run <command>` | an `execute` tool call left running until the turn ends: completed then, or failed when a cancel ended the turn |
//! | `plan <a>;<b>;...` | a plan with those entries, the first in progress |
//! | `ask <title>` | asks permission (`allow`, `always`, `reject`), waits for the answer, then says `chose <optionId>` or `cancelled` |
//! | `form <json>` | asks the user to fill in a form, waits for the answer, then says `form <action> <content>` (see "Asking with a form") |
//! | `slow <ms>` | works for `<ms>` milliseconds, sending a `.` every 100 ms; a cancel ends the turn as cancelled |
//! | `mode <id>` | reports a switch to mode `<id>` |
//! | `settings` | says the mode, model and thought level of the conversation that received the prompt |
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
//! ## Asking with a form
//!
//! `form` takes the parameters of ACP's `elicitation/create` as one line of
//! JSON, without the `sessionId` and `mode`, which the agent adds: the
//! `message`, the `requestedSchema`, and a `toolCallId` if the form belongs
//! to a call. It is sent as the test wrote it, never parsed and written
//! again, because a form's fields are shown in the order the agent sent and
//! `serde_json` would sort them.
//!
//! What the agent then says is the answer as it read it: the action, and
//! after an `accept` its `content` as JSON with sorted keys. An answer
//! without either shows as `form null`. The turn goes on after all three
//! actions, as ACP leaves it to the agent; only `session/cancel` ends it. A
//! client that offered no form mode when the connection opened is not asked,
//! and the agent says `form not offered`.
//!
//! ## A prompt during a turn
//!
//! A `session/prompt` that arrives while a turn waits (`await`, `slow`,
//! `ask`, `form`) runs as its own turn inside the open one. By default the open
//! turn then carries on and is answered after it, with its own `run`
//! commands completed at its own end. With `--prompt-mid-turn` the agent
//! does what Antigravity (`agy` 1.5.28) does instead: it answers the open
//! prompt `end_turn` at once, drops the rest of that turn's directives, and
//! carries the turn's running `run` commands into the new turn, which
//! completes them at its end before its own answer, or reports them failed
//! if a cancel ends it. Antigravity was seen reporting a turn's own command
//! failed when a cancel stopped it; that a carried one ends the same way is
//! assumed, not observed.
//!
//! The agent answers `session/set_config_option` with the full menu,
//! including the permission mode. It replays a short history on
//! `session/load` and logs every message it receives, one per
//! line, to `--log` when given, so a test can assert on exactly what the
//! client sent (the `_meta`, the order of the launch's settings).
//!
//! A second `session/new` in the same process is a `/clear`: it answers a
//! new id, `<session-id>-2` (then `-3`, ...), and the new conversation
//! starts with its own defaults. A client can still prompt the old one
//! if setup fails. `--refuse-first-clear-mode` makes that happen on cue.
//!
//! `session/new` never answers an id this process already opened, loaded
//! or resumed: it skips to the next number instead. A process started by
//! Restart resumes `<session-id>` without opening anything, so a plain
//! count would make its first `/clear` answer the conversation it already
//! has, which the client rightly refuses as no clear at all (direct-agent
//! R-BWGME), where a real agent's `session/new` names a new conversation.

use std::collections::HashMap;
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
    /// Save the latest single-line `text` exchange here for another
    /// process to replay on load. The reboot test gives the agent its
    /// own file so only the agent can supply the missing transcript.
    #[arg(long)]
    pub replay_text: Option<std::path::PathBuf>,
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
    /// While this file exists, omit the effort option even after a model
    /// switch. A test can change what the next conversation offers without
    /// changing the launch or restarting the fake for a clear.
    #[arg(long)]
    pub omit_effort_while: Option<std::path::PathBuf>,
    /// Open the first clear in accept-edits and refuse its first mode
    /// request. Starting in default would miss the failure path (R-3CZP5).
    #[arg(long)]
    pub refuse_first_clear_mode: bool,
    /// Take a prompt during a turn the way Antigravity does (module docs,
    /// "A prompt during a turn"): the open turn is answered `end_turn` at
    /// once and its running commands carry into the new turn.
    #[arg(long)]
    pub prompt_mid_turn: bool,
}

/// The words that start a directive line (module docs).
const DIRECTIVES: &[&str] = &[
    "text",
    "think",
    "edit",
    "run",
    "plan",
    "ask",
    "form",
    "slow",
    "mode",
    "settings",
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

/// Settings belong to a conversation even while another one opens.
struct Settings {
    mode: String,
    model: String,
    thought: String,
    refuse_mode: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: "default".to_string(),
            model: "flash".to_string(),
            thought: "low".to_string(),
            refuse_mode: false,
        }
    }
}

/// The agent's state across turns.
struct Agent {
    options: Options,
    incoming: mpsc::Receiver<Incoming>,
    log: Option<std::fs::File>,
    /// The conversation addressed by the current request. Turns may
    /// overlap within that conversation, but a clear needs an idle agent.
    session: String,
    /// Highest conversation number issued or resumed (module docs).
    sessions_opened: u32,
    sessions: HashMap<String, Settings>,
    next_request: u64,
    /// The client offered form elicitation when the connection opened.
    forms_offered: bool,
    /// The client's stdin ended.
    ended: bool,
    /// Turns started so far, which numbers each turn for `superseded_through`.
    turns: u64,
    /// The prompts whose turns are running, innermost last, with their turn
    /// numbers: a prompt that arrives during a turn's wait runs inside it.
    open_prompts: Vec<(u64, Value)>,
    /// With `--prompt-mid-turn`, the newest turn a later prompt ended: it and
    /// every turn outside it were answered and stop at their next step.
    superseded_through: u64,
    /// The innermost turn's `run` commands still running, which a turn
    /// ended by a later prompt hands on to that prompt's turn.
    running: Vec<String>,
}

/// How a wait inside a turn ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wait {
    /// What the turn waited for happened.
    Done,
    /// The client cancelled the turn, or stdin ended.
    Cancelled,
    /// A later prompt ended the turn (`--prompt-mid-turn`), which was
    /// answered already.
    Superseded,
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
        session: String::new(),
        sessions_opened: 0,
        sessions: HashMap::new(),
        next_request: 0,
        forms_offered: false,
        ended: false,
        turns: 0,
        open_prompts: Vec::new(),
        superseded_through: 0,
        running: Vec::new(),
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

    /// A scripted switch and a client request both announce the new mode.
    /// Send the update before answering the request so Guarded has to
    /// handle it while its own switch is still outstanding.
    fn switch_mode(&mut self, mode: String) -> anyhow::Result<()> {
        self.sessions
            .get_mut(&self.session)
            .expect("open conversation")
            .mode = mode;
        self.update(
            json!({ "sessionUpdate": "config_option_update", "configOptions": self.config() }),
        )
    }

    /// Return the whole menu for every reply. Dropping effort only in
    /// session/new would let the model change bring it back before the
    /// supervisor decides whether it can restore the previous effort.
    fn config(&self) -> Value {
        let settings = &self.sessions[&self.session];
        let mut options = vec![json!({
            "id": "model", "name": "Model", "category": "model", "currentValue": settings.model,
            "options": [ { "value": "flash", "name": "Flash" }, { "value": "pro", "name": "Pro" } ]
        })];
        if !self
            .options
            .omit_effort_while
            .as_ref()
            .is_some_and(|path| path.exists())
        {
            options.push(json!({
                "id": "thinking", "name": "Thinking", "category": "thought_level", "currentValue": settings.thought,
                "options": [ { "value": "low", "name": "Low" }, { "value": "high", "name": "High" } ]
            }));
        }
        // Leave out the optional category. The client has to recognize
        // the mode by ID. The extra yolo choice exercises bypass detection.
        options.push(json!({
            "id": "mode", "name": "Mode", "type": "select", "currentValue": settings.mode,
            "options": [
                { "value": "default", "name": "Default" },
                { "value": "auto", "name": "Auto", "description": "Asks before acting" },
                { "value": "accept-edits", "name": "Accept edits" },
                { "value": "plan", "name": "Plan" },
                { "value": "yolo", "name": "Bypass permissions" }
            ]
        }));
        Value::Array(options)
    }

    /// Route settings and prompts by their session ID. Opening another
    /// conversation does not tell us which one the client will keep.
    fn handle(&mut self, message: Value) -> anyhow::Result<()> {
        let id = message.get("id").cloned().unwrap_or(Value::Null);
        let method = message.get("method").and_then(Value::as_str).unwrap_or("");
        let params = message.get("params").cloned().unwrap_or(Value::Null);
        if matches!(method, "session/set_config_option" | "session/prompt") {
            let session = params["sessionId"].as_str().context("missing sessionId")?;
            anyhow::ensure!(
                self.sessions.contains_key(session),
                "unknown session {session}"
            );
            self.session = session.to_string();
        }
        match method {
            "initialize" => {
                self.forms_offered =
                    params["clientCapabilities"]["elicitation"]["form"].is_object();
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
                self.session = match self.sessions_opened {
                    1 => self.options.session_id.clone(),
                    n => format!("{}-{n}", self.options.session_id),
                };
                let mut settings = Settings::default();
                if self.options.refuse_first_clear_mode && self.sessions.len() == 1 {
                    settings.mode = "accept-edits".to_string();
                    settings.refuse_mode = true;
                }
                self.sessions.insert(self.session.clone(), settings);
                self.reply(
                    &id,
                    json!({ "sessionId": self.session, "configOptions": self.config() }),
                )
            }
            "session/load" | "session/resume" => {
                self.session = params["sessionId"]
                    .as_str()
                    .context("missing sessionId")?
                    .to_string();
                self.sessions.entry(self.session.clone()).or_default();
                // Restart can resume a numbered conversation. Skip all
                // earlier numbers too, including the original unsuffixed ID.
                let opened = self
                    .session
                    .strip_prefix(&self.options.session_id)
                    .and_then(|rest| rest.strip_prefix('-'))
                    .and_then(|n| n.parse::<u32>().ok())
                    .unwrap_or(1);
                self.sessions_opened = self.sessions_opened.max(opened).max(1);
                if method == "session/load" {
                    let (prompt, reply) = if let Some(path) = &self.options.replay_text {
                        let (session, prompt, reply): (String, String, String) =
                            serde_json::from_slice(&std::fs::read(path)?)?;
                        anyhow::ensure!(self.session == session, "wrong conversation");
                        (prompt, reply)
                    } else {
                        ("earlier prompt".to_string(), "earlier reply".to_string())
                    };
                    self.update(json!({ "sessionUpdate": "user_message_chunk",
                                        "content": { "type": "text", "text": prompt } }))?;
                    self.say(&reply)?;
                }
                self.reply(&id, json!({ "configOptions": self.config() }))
            }
            "session/set_config_option" => {
                let value = params["value"].as_str().unwrap_or("").to_string();
                let settings = self
                    .sessions
                    .get_mut(&self.session)
                    .expect("open conversation");
                match params["configId"].as_str() {
                    Some("mode") if std::mem::take(&mut settings.refuse_mode) => {
                        return send(&json!({ "jsonrpc": "2.0", "id": id,
                            "error": { "code": -32000, "message": "mode change refused" } }));
                    }
                    Some("mode") => self.switch_mode(value)?,
                    Some("model") => settings.model = value,
                    Some("thinking") => settings.thought = value,
                    _ => {}
                }
                self.reply(&id, json!({ "configOptions": self.config() }))
            }
            "session/prompt" => {
                // Antigravity's handling (`--prompt-mid-turn`): the open
                // turn is over as far as the client is told, and its running
                // commands carry into the new one.
                let superseding = self.options.prompt_mid_turn && !self.open_prompts.is_empty();
                if superseding {
                    let (turn, open) = self.open_prompts.last().cloned().expect("checked");
                    self.reply(&open, json!({ "stopReason": "end_turn" }))?;
                    self.superseded_through = turn;
                }
                self.turn(&id, &params, superseding)
            }
            "session/cancel" => Ok(()),
            _ if !id.is_null() && method.is_empty() => Ok(()),
            _ if !id.is_null() => send(&json!({ "jsonrpc": "2.0", "id": id,
                "error": { "code": -32601, "message": "method not found" } })),
            _ => Ok(()),
        }
    }

    /// The number of the innermost running turn, 0 outside any.
    fn current_turn(&self) -> u64 {
        self.open_prompts.last().map_or(0, |(turn, _)| *turn)
    }

    /// Whether a later prompt ended turn `turn` (`--prompt-mid-turn`).
    fn superseded(&self, turn: u64) -> bool {
        turn != 0 && self.superseded_through >= turn
    }

    /// Run one prompt's directives, then answer the prompt, unless a later
    /// prompt ended the turn first (it was answered then). A turn that ends
    /// an open one (`superseding`) takes that turn's running commands as its
    /// own; any other turn inside an open one keeps its commands apart, and
    /// the open turn gets its own back when the inner one is done.
    fn turn(&mut self, id: &Value, params: &Value, superseding: bool) -> anyhow::Result<()> {
        self.turns += 1;
        let this_turn = self.turns;
        self.open_prompts.push((this_turn, id.clone()));
        let outer_running = if superseding {
            Vec::new()
        } else {
            std::mem::take(&mut self.running)
        };
        let result = self.run_turn(id, params, this_turn);
        self.open_prompts.retain(|(turn, _)| *turn != this_turn);
        self.running = outer_running;
        result
    }

    /// The body of [`Self::turn`]: the directives, then the answer.
    fn run_turn(&mut self, id: &Value, params: &Value, this_turn: u64) -> anyhow::Result<()> {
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
        for line in text.lines() {
            if self.superseded(this_turn) {
                return Ok(());
            }
            let (word, rest) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
            match word {
                "text" => {
                    if let Some(path) = &self.options.replay_text {
                        anyhow::ensure!(line == text, "replay expects a single text directive");
                        std::fs::write(path, serde_json::to_vec(&(&self.session, &text, rest))?)?;
                    }
                    self.say(rest)?;
                }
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
                    self.running.push(call);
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
                    None if self.superseded(this_turn) => return Ok(()),
                    None => {
                        self.say("cancelled")?;
                        stop = "cancelled";
                        break;
                    }
                },
                "form" if !self.forms_offered => self.say("form not offered")?,
                "form" => match self.form(rest)? {
                    Wait::Done => {}
                    Wait::Cancelled => {
                        stop = "cancelled";
                        break;
                    }
                    Wait::Superseded => return Ok(()),
                },
                "slow" => {
                    let millis = rest.trim().parse().unwrap_or(1000);
                    match self.work(Duration::from_millis(millis))? {
                        Wait::Done => {}
                        Wait::Cancelled => {
                            stop = "cancelled";
                            break;
                        }
                        Wait::Superseded => return Ok(()),
                    }
                }
                "mode" => self.switch_mode(rest.trim().to_string())?,
                "settings" => {
                    let settings = &self.sessions[&self.session];
                    self.say(&format!(
                        "{} {} {}",
                        settings.mode, settings.model, settings.thought
                    ))?;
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
                "await" => match self.await_path(std::path::Path::new(rest.trim()))? {
                    Wait::Done => {}
                    Wait::Cancelled => {
                        stop = "cancelled";
                        break;
                    }
                    Wait::Superseded => return Ok(()),
                },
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
        if self.superseded(this_turn) {
            return Ok(());
        }
        // A cancel ends the commands the turn still has running, its own and
        // any it carried from a turn it superseded, and the agent reports
        // them failed, as `agy` 1.5.28 reports a command a cancel stopped
        // (harness-antigravity R-7SXR6; its probe, in `spec-lore/HISTORY.md`,
        // covered a turn's own command, and a carried command is assumed to
        // end the same way). Reporting them completed
        // would tell the client a stopped command succeeded, and an
        // end-to-end test of cancelling such a turn would then pass against
        // a client that shows the stopped command as a success.
        let status = if stop == "cancelled" {
            "failed"
        } else {
            "completed"
        };
        for call in std::mem::take(&mut self.running) {
            self.update(
                json!({ "sessionUpdate": "tool_call_update", "toolCallId": call,
                                "status": status }),
            )?;
        }
        self.reply(id, json!({ "stopReason": stop }))
    }

    fn call_id(&mut self) -> String {
        self.next_request += 1;
        format!("call-{}", self.next_request)
    }

    /// Ask for permission and wait for the answer: the chosen option, or
    /// `None` when the client cancelled or a later prompt ended the turn.
    /// Other messages meanwhile are handled as usual; a cancel is answered
    /// by the client's own `cancelled` reply to the request, as ACP
    /// requires.
    fn ask(&mut self, title: &str) -> anyhow::Result<Option<String>> {
        let this_turn = self.current_turn();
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
            if self.superseded(this_turn) {
                return Ok(None);
            }
        }
    }

    /// Ask the user to fill in the form `params` describes (module docs,
    /// "Asking with a form"), wait for the answer and say what it was.
    ///
    /// A cancelled turn ends the wait at once. The client also answers the
    /// form then, as ACP requires, and that answer is read later as one to a
    /// request nothing waits for; a test checks for it in `--log`.
    fn form(&mut self, params: &str) -> anyhow::Result<Wait> {
        let this_turn = self.current_turn();
        self.next_request += 1;
        let request = format!("form-{}", self.next_request);
        let members = params
            .trim()
            .strip_prefix('{')
            .with_context(|| format!("a form's parameters are a JSON object, not {params}"))?;
        write_raw(&format!(
            r#"{{"jsonrpc":"2.0","id":"{request}","method":"elicitation/create","params":{{"sessionId":{},"mode":"form",{members}}}"#,
            json!(self.session)
        ))?;
        loop {
            let Some(message) = self.receive(None)? else {
                return Ok(Wait::Cancelled);
            };
            if message["method"] == "session/cancel" {
                return Ok(Wait::Cancelled);
            }
            if message["id"] == request.as_str() && message.get("method").is_none() {
                let answer = &message["result"];
                let mut said = format!("form {}", answer["action"].as_str().unwrap_or("null"));
                if let Some(content) = answer.get("content") {
                    said.push_str(&format!(" {content}"));
                }
                self.say(&said)?;
                return Ok(Wait::Done);
            }
            self.handle(message)?;
            if self.superseded(this_turn) {
                return Ok(Wait::Superseded);
            }
        }
    }

    /// Wait until `path` exists, handling other messages meanwhile. Polls
    /// every 50 ms and prints nothing, unlike `slow`.
    fn await_path(&mut self, path: &std::path::Path) -> anyhow::Result<Wait> {
        let this_turn = self.current_turn();
        loop {
            if path.exists() {
                return Ok(Wait::Done);
            }
            match self.receive(Some(Duration::from_millis(50)))? {
                Some(message) if message["method"] == "session/cancel" => {
                    return Ok(Wait::Cancelled);
                }
                Some(message) => self.handle(message)?,
                None if self.ended => return Ok(Wait::Cancelled),
                None => {}
            }
            if self.superseded(this_turn) {
                return Ok(Wait::Superseded);
            }
        }
    }

    /// Work for `duration`, a `.` every 100 ms, handling other messages
    /// meanwhile (`slow`).
    fn work(&mut self, duration: Duration) -> anyhow::Result<Wait> {
        let this_turn = self.current_turn();
        let end = Instant::now() + duration;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(Wait::Done);
            }
            match self.receive(Some(left.min(Duration::from_millis(100))))? {
                Some(message) if message["method"] == "session/cancel" => {
                    return Ok(Wait::Cancelled);
                }
                Some(message) => self.handle(message)?,
                None if self.ended => return Ok(Wait::Cancelled),
                None => self.say(".")?,
            }
            if self.superseded(this_turn) {
                return Ok(Wait::Superseded);
            }
        }
    }
}
