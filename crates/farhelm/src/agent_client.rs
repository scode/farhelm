//! The in-session client: how `farhelm spawn` and `farhelm agent` reach the
//! supervisor of the session they run inside.
//!
//! Both commands read the same injected environment, dial the same socket,
//! authenticate with the same session credential, send exactly one request,
//! and read exactly one reply. The supervisor relays both to the helm.
//! A spawn asks it to create a session on the caller's host.
//! That shared round trip lives in [`one_shot_request`], so the rules
//! for everything that can go wrong once a request is on the socket — the
//! outcome-unknown warning for a lost reply to a mutation ([`lost_reply`])
//! and the escaping of peer-written error prose — cannot drift apart
//! between the two commands again. They once had: `spawn` printed a
//! supervisor's refusal unescaped and said nothing when the reply to its
//! create was lost, where `agent create` did both.
//!
//! The environment itself is read once, into [`SessionEnv`], by `main`'s
//! dispatch. The in-session hook reads the same three variables for a
//! different purpose and with laxer rules; both readings live on that one
//! type so they cannot disagree about which variables a session carries.

use crate::hook::HookCredential;
use crate::render::safe_error_message;
use anyhow::Context;
use farhelm_proto::io::{FrameReader, FrameWriter, handshake_with_session_auth, parse_control};
use farhelm_proto::{AgentOutcome, AgentReply, ControlMsg, SessionAuth};
use farhelm_supervisor::launch::{
    SESSION_ID_ENV_VAR, SESSION_TOKEN_ENV_VAR, SUPERVISOR_SOCK_ENV_VAR,
};
use farhelm_supervisor::service::hook_log_path;
use std::ffi::{OsStr, OsString};
use std::io::Write as _;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------
// The injected session environment
// ---------------------------------------------------------------------------

/// The three values a Farhelm session injects into every process it runs,
/// exactly as read: the session's id, its credential, and the supervisor
/// socket to present them to.
///
/// Held raw (`OsString`, each possibly absent) because the two consumers
/// judge them differently. [`SessionEnv::dial`] requires all three values.
/// It distinguishes an ordinary terminal from an incomplete session
/// environment. The hook's readings ([`SessionEnv::hook_log`],
/// [`SessionEnv::hook_credential`]) are lenient and partial: a hook must
/// never fail the agent it runs under, and it still wants to log whatever
/// it can when only some of the values are present.
///
/// Built only by [`SessionEnv::from_env`] outside tests. Tests construct it
/// directly instead, so none of them reads or changes the environment of
/// the process running them (a test suite started inside a Farhelm session
/// already carries all three variables).
#[derive(Debug, Default, Clone)]
pub(crate) struct SessionEnv {
    pub(crate) session_id: Option<OsString>,
    pub(crate) token: Option<OsString>,
    pub(crate) socket: Option<OsString>,
}

/// A validated [`SessionEnv`]: everything needed to dial and authenticate.
#[derive(Debug, Clone)]
pub(crate) struct SessionDial {
    /// The session this process runs inside, which the credential proves.
    pub(crate) session_id: String,
    token: String,
    socket: PathBuf,
}

impl SessionEnv {
    /// Read the three injected variables from this process's environment.
    /// The one place outside the supervisor's own startup that this binary
    /// reads them.
    pub(crate) fn from_env() -> SessionEnv {
        SessionEnv {
            session_id: std::env::var_os(SESSION_ID_ENV_VAR),
            token: std::env::var_os(SESSION_TOKEN_ENV_VAR),
            socket: std::env::var_os(SUPERVISOR_SOCK_ENV_VAR),
        }
    }

    /// Validate the injected contract before the first socket operation.
    ///
    /// A session id with no token is the recognizable upgrade edge: a
    /// session started before spawn support carries no credential and must
    /// be restarted. Outside a session there's no configuration to repair.
    /// Name missing variables only for a partially populated environment.
    ///
    /// `command` is the user-facing name of the command being run —
    /// `farhelm spawn` or `farhelm agent` — because an error that named the
    /// wrong one sends a user to diagnose a feature they did not invoke.
    pub(crate) fn dial(&self, command: &str) -> anyhow::Result<SessionDial> {
        if self.session_id.is_none() && self.token.is_none() && self.socket.is_none() {
            anyhow::bail!("{command} works only inside a session started by Farhelm.");
        }
        if self.session_id.is_some() && self.token.is_none() {
            anyhow::bail!(
                "this session predates spawn support (it carries no injected session credential) \
                 and must be restarted before running {command}"
            );
        }
        let socket = self
            .socket
            .clone()
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "{SUPERVISOR_SOCK_ENV_VAR} is required; {command} will not guess which \
                     supervisor to dial"
                )
            })?
            .into_string()
            .map_err(|_| anyhow::anyhow!("{SUPERVISOR_SOCK_ENV_VAR} is not valid UTF-8"))?;
        let session_id = self
            .session_id
            .clone()
            .with_context(|| format!("{SESSION_ID_ENV_VAR} is required inside a Farhelm session"))?
            .into_string()
            .map_err(|_| anyhow::anyhow!("{SESSION_ID_ENV_VAR} is not valid UTF-8"))?;
        let token = self
            .token
            .clone()
            .with_context(|| {
                format!("{SESSION_TOKEN_ENV_VAR} is required inside a Farhelm session")
            })?
            .into_string()
            .map_err(|_| anyhow::anyhow!("{SESSION_TOKEN_ENV_VAR} is not valid UTF-8"))?;
        Ok(SessionDial {
            session_id,
            token,
            socket: PathBuf::from(socket),
        })
    }

    /// Where the hook writes its diagnostic log for this session:
    /// `<state_dir>/hook-log/<session>.log`, where the state directory is
    /// the socket's own directory.
    ///
    /// The file name under the state directory comes from the supervisor's
    /// own `hook_log_path`, the function its delete uses to remove the file,
    /// so the two cannot disagree; this side only supplies the state
    /// directory, as the socket's parent. Needs only the id and the socket,
    /// not the token, on purpose: a half-configured environment (id and
    /// socket present, token missing) is exactly the situation whose only
    /// evidence is this file, so it must still get one. A non-UTF-8 value
    /// counts as absent: the supervisor's own ids and paths are UTF-8, so a
    /// value that is not cannot be ours.
    pub(crate) fn hook_log(&self) -> Option<PathBuf> {
        let id = self.session_id.as_ref()?.to_str()?;
        let socket = std::path::Path::new(self.socket.as_ref()?.to_str()?);
        Some(hook_log_path(socket.parent()?, id))
    }

    /// Where the hook drops its report, or `None` unless all three values
    /// are present and UTF-8.
    ///
    /// Anything short of all three is "no credential": this is not a
    /// Farhelm launch to report for, whether the environment is absent
    /// entirely or a session predating spawn support left the token out.
    /// The token is required but not carried: the report lands in the
    /// supervisor's private state directory (the socket's parent) and needs
    /// no secret, but a launch without one is not one this supervisor made.
    pub(crate) fn hook_credential(&self) -> Option<HookCredential> {
        self.token.as_ref()?.to_str()?;
        let socket = std::path::Path::new(self.socket.as_ref()?.to_str()?);
        Some(HookCredential {
            session_id: self.session_id.as_ref()?.to_str()?.to_string(),
            state_dir: socket.parent()?.to_path_buf(),
        })
    }

    /// Resolve a report destination and its log from a complete launch-local pair or the existing environment.
    /// Muse strips the injected variables from hook children. Its explicit pair names the same report directory
    /// without carrying the token that authenticates socket requests. The supervisor still owns report attribution.
    /// A partial pair can fall back to the environment as a whole. Mixing sources could put a report on the wrong host.
    pub(crate) fn hook_inputs(
        &self,
        session_id: Option<&OsStr>,
        supervisor_socket: Option<&Path>,
    ) -> (Option<HookCredential>, Option<PathBuf>) {
        let (Some(id), Some(socket)) = (session_id, supervisor_socket) else {
            return (self.hook_credential(), self.hook_log());
        };
        let (Some(id), Some(state_dir)) = (
            id.to_str(),
            socket
                .to_str()
                .and_then(|socket| Path::new(socket).parent()),
        ) else {
            return (None, None);
        };
        // The log and the report must use the same valid session component. A malformed explicit id names neither.
        if farhelm_supervisor::hook_report::session_dir(state_dir, id).is_none() {
            return (None, None);
        }
        let credential = HookCredential {
            session_id: id.to_owned(),
            state_dir: state_dir.to_path_buf(),
        };
        (Some(credential), Some(hook_log_path(state_dir, id)))
    }
}

// ---------------------------------------------------------------------------
// The shared round trip
// ---------------------------------------------------------------------------

/// The `req_id` of the one request a [`one_shot_request`] connection carries.
pub(crate) const REQUEST_ID: u64 = 1;

/// Connect, authenticate, send `request`, and return the one reply.
///
/// `request` must carry [`REQUEST_ID`]. `what` names the request in errors
/// ("spawn", "agent"); `mutating` says whether it can change anything,
/// which decides the wording of every failure after the write (see
/// [`lost_reply`]).
///
/// Handled here, identically for every caller: failures before the request
/// is sent are plain errors (nothing happened); a closed socket, a read
/// error, or an undecodable frame after it is sent goes through
/// [`lost_reply`]; and a `ControlMsg::Error` the supervisor wrote, whether
/// for this request or for the credential itself (`req_id` 0), is returned
/// as its own escaped, bounded message with no doubt appended, because it
/// is the peer's definitive statement that the request failed. Every other
/// reply comes back for the caller to match; one it cannot use should go
/// through [`unexpected_reply`].
///
/// NO TIMEOUT, deliberately. For an agent request the supervisor bounds the
/// upcall (`AGENT_UPCALL_TIMEOUT`) and is the only party that can tell "no
/// helm is connected" from "a helm has it and is slow"; a deadline here would
/// collapse the two and fire first, hiding the specific error the relay was
/// about to send. That holds for a spawn too, which is relayed to the helm
/// like every other acting verb, and for a wait on the user's approval,
/// which the supervisor's budget covers (`AgentVerb::may_wait_for_user`).
pub(crate) async fn one_shot_request(
    dial: &SessionDial,
    request: ControlMsg,
    mutating: bool,
    what: &str,
) -> anyhow::Result<ControlMsg> {
    let stream = tokio::net::UnixStream::connect(&dial.socket)
        .await
        .with_context(|| format!("connecting to supervisor socket {}", dial.socket.display()))?;
    let (read, write) = tokio::io::split(stream);
    let mut reader = FrameReader::new(read);
    let mut writer = FrameWriter::new(write);
    // The hello this sends carries `role: "spawn"` — the one spelling
    // `handshake_with_session_auth` has, shared with the conversation hook,
    // which is not a spawn either. It is deliberately harmless: `role` is
    // diagnostic free text and never an authorization input (see
    // `ControlMsg::Hello::role`); presence of `auth` is what selects
    // restricted admission. Left as-is rather than widened here so all
    // session-authenticated callers keep one handshake.
    handshake_with_session_auth(
        &mut reader,
        &mut writer,
        SessionAuth {
            session_id: dial.session_id.clone(),
            token: dial.token.clone(),
        },
    )
    .await
    .context("performing the authenticated supervisor handshake")?;

    writer
        .write_control(&request)
        .await
        .with_context(|| format!("sending the {what} request"))?;

    // Past the write, every way of not getting a reply is an ending
    // [`lost_reply`] has to classify: the request is already on the socket,
    // and the supervisor may have acted on it (or, for an agent request,
    // forwarded it to a helm) before dying.
    let frame = match reader.read_frame().await {
        Ok(Some(frame)) => frame,
        Ok(None) => {
            return Err(lost_reply(
                "the supervisor closed before answering",
                mutating,
            ));
        }
        Err(error) => {
            return Err(lost_reply(
                &format!("reading the {what} reply failed: {error}"),
                mutating,
            ));
        }
    };
    let reply = match parse_control(&frame) {
        Ok(reply) => reply,
        // A frame arrived and could not be read. That is not the same as no
        // frame arriving, but it licenses exactly the same conclusion: the
        // request went out and nothing came back that says what became of
        // it. Classified rather than returned as a decode error for the
        // reason [`lost_reply`] exists — prose about JSON tells the reader
        // nothing about whether their request landed.
        Err(error) => {
            return Err(lost_reply(
                &format!("the {what} reply could not be decoded: {error}"),
                mutating,
            ));
        }
    };
    match reply {
        // Still possible, and not a protocol violation: the supervisor
        // sends an uncorrelated `Error` when it refuses the CREDENTIAL,
        // before any request has been read (see
        // `io::handshake_with_session_auth`).
        //
        // Deliberately NOT routed through `lost_reply`, unlike every other
        // arm here: this is the peer's own definitive statement that the
        // request failed, in its own words, which is precisely the thing an
        // outcome-unknown ending exists for the absence of. Appending "the
        // outcome is unknown" to a refusal the supervisor authored would
        // manufacture doubt it did not express.
        //
        // Escaped like every other piece of peer prose this process prints:
        // `main`'s default `Result` printer puts the message on stderr with
        // no escaping of its own.
        ControlMsg::Error {
            req_id: 0 | REQUEST_ID,
            message,
            ..
        } => anyhow::bail!(safe_error_message(&message)),
        other => Ok(other),
    }
}

/// The error for a reply this process cannot correlate or interpret: a
/// response carrying somebody else's `req_id`, an unrelated control
/// message, an `Error` for a request that was never made.
///
/// The request itself went out, so a mutation's ending here is
/// outcome-unknown for the same reason a decode failure's is. Names the
/// reply's variant rather than printing it, because a message carries
/// session ids, invocations, and working directories, and a broken peer's
/// reply can be as large as it chose to make it.
pub(crate) fn unexpected_reply(what: &str, reply: &ControlMsg, mutating: bool) -> anyhow::Error {
    lost_reply(
        &format!(
            "the supervisor sent an unexpected {what} reply ({})",
            reply.variant_name()
        ),
        mutating,
    )
}

// ---------------------------------------------------------------------------
// `farhelm spawn`
// ---------------------------------------------------------------------------

/// Parsed spawn inputs.
pub(crate) struct SpawnArgs {
    pub(crate) cwd: Option<PathBuf>,
    pub(crate) title: Option<String>,
    /// A one-time selector for the child's launch, separate from its reusable choices.
    pub(crate) conversation: Option<String>,
    pub(crate) launch: SpawnLaunch,
    pub(crate) idempotency_key: Option<String>,
}

/// What a spawned child runs. Either way the spawn is relayed to the
/// helm that owns this host, which asks the user before it creates anything.
pub(crate) enum SpawnLaunch {
    /// `--inherit-agent`: this session's own stored launch, which this
    /// host's supervisor fills in as it relays the request.
    Inherit,
    /// Launch flags and templates, which only the helm can resolve
    /// (it owns the templates and composes agent launches). The folder and
    /// title are added by [`spawn_session`].
    Flags {
        templates: Vec<String>,
        // Template fields grow with launcher choices. The inherited case has
        // no edits, so only flag-based requests own this larger payload.
        edits: Box<farhelm_proto::launcher::TemplateFields>,
    },
}

/// Create one child under the environment's session authority.
///
/// This is the centralized scripting contract for `farhelm spawn`: validate
/// all three injected environment values before dialing, preserve the cwd's
/// lexical spelling (an ordinary relative input resolves against this
/// process's cwd; a `~`-prefixed input is forwarded verbatim for the
/// supervisor's own expansion — see [`spawn_cwd`]), authenticate the
/// connection, and return the child id for the sole stdout line. A created
/// reply means creation succeeded regardless of the status snapshot it
/// carries; every refusal and protocol mismatch is an error and therefore
/// produces no id.
///
/// Every spawn is relayed to the owning helm as an agent `create` placed
/// on this session's own host, because the helm asks the user before it
/// creates anything (R-PHYNF). With launch flags the
/// helm resolves the launch; with `--inherit-agent` this host's supervisor
/// fills in the session's own stored launch on the way up. With no helm
/// connected, either is the relay's own "no helm is connected" refusal.
///
/// A create is a mutation, so a reply lost after the request went out
/// carries the outcome-unknown warning: the child may already be running.
pub(crate) async fn spawn_session(env: &SessionEnv, args: SpawnArgs) -> anyhow::Result<String> {
    let cwd = args.cwd.map(spawn_cwd).transpose()?;
    let (templates, mut edits, inherit_agent) = match args.launch {
        SpawnLaunch::Inherit => {
            if cwd.is_none() {
                anyhow::bail!("farhelm spawn --inherit-agent needs --cwd");
            }
            (
                Vec::new(),
                farhelm_proto::launcher::TemplateFields::default(),
                true,
            )
        }
        SpawnLaunch::Flags { templates, edits } => (templates, *edits, false),
    };
    edits.destination = cwd.map(farhelm_proto::launcher::TemplateDestination::Folder);
    edits.name = args.title;
    let (_asking, reply) = relay_request(
        env,
        "farhelm spawn",
        farhelm_proto::AgentVerb::Create {
            host: None,
            templates,
            edits,
            conversation: args.conversation,
            intent_key: args.idempotency_key,
            confirm_yolo: false,
            spawn: Some(farhelm_proto::SpawnPlacement {
                inherit_agent,
                // Filled in by this session's supervisor on the way up; one
                // sent from here would be refused.
                inherited_launch: None,
            }),
        },
    )
    .await?;
    match reply {
        AgentReply::Created { session } => Ok(session.id),
        // `agent_request` has already checked the reply's tag, so this is a
        // defect rather than a peer's answer.
        _ => anyhow::bail!("the helm answered spawn with something other than a new session"),
    }
}

/// A spawn's working directory as it crosses the wire.
///
/// `~`-prefixed paths are forwarded verbatim: the SUPERVISOR owns that
/// contract (R-A9P49 — `~` expands against its own home, `~user` is its
/// refusal to give), and a spawn always targets the same host it runs on,
/// so nothing is gained by resolving locally. Absolutizing them here would
/// instead manufacture `<cwd>/~...` — a path that at best fails as
/// nonexistent and at worst names a real directory literally called
/// `~user`, silently dodging the supervisor's refusal. Ordinary relative
/// paths keep resolving against this process's cwd, which is the spelling a
/// shell user means.
fn spawn_cwd(cwd: PathBuf) -> anyhow::Result<String> {
    let cwd = if cwd.is_absolute() || cwd.to_str().is_some_and(|c| c.starts_with('~')) {
        cwd
    } else {
        std::env::current_dir()
            .context("reading farhelm spawn's current directory")?
            .join(cwd)
    };
    Ok(cwd
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("spawn working directory is not valid UTF-8"))?
        .to_string())
}

// ---------------------------------------------------------------------------
// `farhelm agent`
// ---------------------------------------------------------------------------

/// How long an acting verb waits quietly before the CLI says it may be
/// waiting for the user's approval.
const APPROVAL_NOTICE_DELAY: std::time::Duration = std::time::Duration::from_secs(2);

/// The default stderr notice once an acting verb has waited
/// [`APPROVAL_NOTICE_DELAY`]. Worded as a possibility: a host whose setting
/// says not to ask, or a slow target, produces the same quiet spell.
pub(crate) const APPROVAL_NOTICE: &str = "farhelm: waiting for the helm; if Farhelm is asking \
     the user to approve this request, it waits up to 9 minutes for their answer";

/// The CLI cannot see the recipe behind a template or clone source. Keep
/// the extra wait conditional so a fleet launch gets no promise of a build.
const ENVIRONMENT_NOTICE: &str = "farhelm: waiting for the helm. If Farhelm asks for approval, \
    it waits up to 9 minutes for an answer. If this request creates a new sandbox or container, \
    Farhelm waits up to 30 more minutes for it after approval. If this command stops after approval, \
    the build continues. Check `farhelm agent sessions` once it finishes or before retrying.";

/// Include build advice only when the helm could choose a recipe.
/// Keep this separate from [`farhelm_proto::AgentVerb::may_launch_environment`]
/// (R-VG710). Its broader test would give spawn the build notice.
fn approval_notice(request: &farhelm_proto::AgentVerb) -> &'static str {
    use farhelm_proto::AgentVerb;
    match request {
        AgentVerb::CreateEnvironment { .. } | AgentVerb::Clone { host: None, .. } => {
            ENVIRONMENT_NOTICE
        }
        AgentVerb::Create {
            host: None,
            spawn: None,
            templates,
            ..
        } if !templates.is_empty() => ENVIRONMENT_NOTICE,
        AgentVerb::Create { .. }
        | AgentVerb::Clone { .. }
        | AgentVerb::Hosts { .. }
        | AgentVerb::Sessions { .. }
        | AgentVerb::Agents { .. }
        | AgentVerb::Templates { .. }
        | AgentVerb::OpenUrl { .. }
        | AgentVerb::Notify { .. }
        | AgentVerb::Rename { .. }
        | AgentVerb::Stop { .. }
        | AgentVerb::Prompt { .. }
        | AgentVerb::Delete { .. }
        | AgentVerb::Restart { .. }
        | AgentVerb::TemplateCreate { .. }
        | AgentVerb::TemplateEdit { .. }
        | AgentVerb::TemplateDelete { .. }
        | AgentVerb::HostAdd { .. }
        | AgentVerb::HostEdit { .. }
        | AgentVerb::HostRemove { .. } => APPROVAL_NOTICE,
    }
}

/// Print one line on stderr about a request that was sent, and go on whether or not anybody can read it (R-MCNT4).
///
/// `eprintln!` is wrong for these lines because it panics on an unwritable stderr. While the CLI waits, the request is
/// already with the helm and the user may still approve it; once an answer is in, the work is done, and a created
/// session's id is already on stdout. A panic would report either as a failed command, and a caller told that a create
/// failed would retry one it must not repeat. A line nobody can read is the acceptable loss.
///
/// Not for errors, nor for a warning printed before anything is sent: no finished work is lost there.
pub(crate) fn print_notice(line: impl std::fmt::Display) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

/// Ask the helm one question, or tell it to act, from inside a session, and
/// return the asking session's own id alongside the answer.
///
/// Neither command needs a route to the helm or a credential for it.
/// The supervisor forwards the request over the connection the helm opened
/// and relays the answer back. See `farhelm-supervisor`'s
/// `service::agent_relay`.
///
/// The asking session's id travels back out because it is the one thing a
/// caller cannot otherwise recover after this call: `Stop`'s reply
/// ([`farhelm_proto::AgentReply::Stopped`]) carries no fields at all, so a
/// confirmation naming WHICH session stopped — when the caller sent no
/// `--session` and meant "this one" — has nowhere else to read that id
/// from. `Rename` does not need it; its reply is the
/// updated row.
///
/// NO TIMEOUT here, deliberately. The supervisor bounds the upcall
/// (`AGENT_UPCALL_TIMEOUT`) and is the only party that can tell "no helm is
/// connected" from "a helm has it and is slow"; a deadline on this side
/// would collapse those into one unactionable failure and would fire first,
/// hiding the specific error the relay was about to send.
pub(crate) async fn agent_request(
    env: &SessionEnv,
    request: farhelm_proto::AgentVerb,
) -> anyhow::Result<(String, AgentReply)> {
    relay_request(env, "farhelm agent", request).await
}

/// [`agent_request`] for a command other than `farhelm agent`, named in
/// its environment and dial errors: `farhelm spawn` with launch flags is
/// relayed the same way, and its caller should read its own command's name.
pub(crate) async fn relay_request(
    env: &SessionEnv,
    command: &str,
    request: farhelm_proto::AgentVerb,
) -> anyhow::Result<(String, AgentReply)> {
    // Captured before the request goes out, because the reply's own tag is
    // the only thing that can be checked against it — see [`ReplyKind`].
    let expected = ReplyKind::of_verb(&request);
    // Also captured before `request` is moved into the frame below, for the
    // other question this function can no longer answer afterwards: whether
    // the thing that went out CHANGES something. See [`lost_reply`].
    let mutating = request.is_mutating();
    let notice = request
        .may_wait_for_user()
        .then(|| approval_notice(&request));
    let dial = env.dial(command)?;
    let session_id = dial.session_id.clone();
    let exchange = one_shot_request(
        &dial,
        ControlMsg::AgentRequest {
            req_id: REQUEST_ID,
            session_id: session_id.clone(),
            request,
        },
        mutating,
        "agent",
    );
    tokio::pin!(exchange);
    // An acting verb can sit for minutes while the helm waits for the user's
    // approval, and an agent watching a silent command cannot tell that from
    // a hang. Said once, locally, after a short quiet spell (R-M5C5G); nothing
    // travels the relay for it, and a host that is not asked about answers
    // before it fires.
    let reply = if let Some(notice) = notice {
        tokio::select! {
            reply = &mut exchange => reply,
            () = tokio::time::sleep(APPROVAL_NOTICE_DELAY) => {
                print_notice(notice);
                exchange.await
            }
        }
    } else {
        exchange.await
    }?;
    match reply {
        ControlMsg::AgentResponse {
            req_id: REQUEST_ID,
            outcome,
        } => match outcome {
            AgentOutcome::Ok { reply } => {
                // The tag exists precisely so this can be checked. A
                // response is handed back by `req_id` alone across two
                // hops, so a peer that correlated a sessions listing with a
                // hosts request would otherwise have that listing printed
                // under `farhelm agent hosts` — authoritative-looking output
                // answering a question nobody asked.
                let got = ReplyKind::of(&reply);
                if got != expected {
                    // Verb- and shape-neutral wording. Two of the five
                    // requests this can report on are not questions and
                    // three of the four replies are not listings, so the
                    // old "answered the X question with a Y listing" was
                    // wrong for most of the pairs it could actually print
                    // — a rename answered with a stop confirmation being
                    // the plainest case.
                    //
                    // Routed through `lost_reply` rather than bailed
                    // outright: a peer that answered a `stop` with a
                    // session row is broken, but a broken peer is at least
                    // as likely to have stopped the session and then
                    // mis-answered as to have done nothing, and this
                    // process cannot tell those apart. The remedy belongs
                    // to every post-write ending of a mutation, not only
                    // the tidy ones.
                    return Err(lost_reply(
                        &format!(
                            "the helm answered with a {} where a {} was expected",
                            got.noun(),
                            expected.noun()
                        ),
                        mutating,
                    ));
                }
                if let AgentReply::HostAddAccepted { destination, .. } = &reply
                    && farhelm_proto::approvals::validate_host_add_destination(destination).is_err()
                {
                    return Err(lost_reply(
                        "the helm returned an invalid approved destination",
                        mutating,
                    ));
                }
                Ok((session_id, reply))
            }
            // The TEXT is rendered verbatim whoever wrote it — the
            // supervisor's relay, or the helm's own listing — because
            // R-0GZCQ's actionable-error rule applies to both hops and
            // neither side's prose improves by being paraphrased here. The
            // BYTES are not, though: with the lifecycle verbs landed, this
            // is the first `AgentOutcome::Err` that can carry a TARGET
            // supervisor's own free-text refusal (a rejected rename title,
            // say) rather than only this build's own fixed sentences, and
            // `main`'s default `Result` printer puts an uncaught `bail!`
            // string on stderr with no escaping of its own — unlike every
            // successful confirmation, which already runs its dynamic
            // fields through `safe_cell`. `safe_error_message` gives this
            // path the same floor.
            AgentOutcome::Err { message, .. } => anyhow::bail!(safe_error_message(&message)),
        },
        other => Err(unexpected_reply("agent", &other, mutating)),
    }
}

/// The error for a reply that never usably arrived, in the two vocabularies
/// that situation has once the request itself is known to have gone out.
///
/// EVERY post-write ending but one comes through here, and the breadth is
/// the point rather than an accident of where the calls happen to sit: the
/// socket dying, a frame that will not decode, a response correlated with
/// somebody else's `req_id`, a control message that answers nothing, a
/// success reply of the wrong shape. They look nothing alike and they all
/// license exactly one conclusion — the request went out, and nothing came
/// back that says what became of it. The single exclusion is a
/// `ControlMsg::Error` the supervisor itself wrote, which IS a statement
/// about the outcome and must not have doubt appended to it.
///
/// The local socket dying takes every `ErrorKind` with it — there is no
/// `AgentOutcome` left to carry a classification — so this is the one place
/// the distinction can still be made, and the CLI is the one party that can
/// still make it: it knows the verb it sent and that its write completed.
/// The facts are identical either way (the request reached the supervisor's
/// socket; the supervisor may have forwarded it to a helm, which may have
/// applied it on another host; the answer was lost), and what differs is
/// what the reader should do next. A listing has nothing to double-apply
/// and gets the plain transport wording, which already reads as "ask
/// again". A MUTATION — a rename/stop/restart, or a create/clone that may
/// by now have a session running on some host — may ALREADY have taken
/// effect, so it gets
/// the same "look before you retry" remedy the relay's own delivered-but-
/// unanswered endings carry — one sentence across every hop, rather than a
/// helpful answer that stops at the process boundary.
fn lost_reply(cause: &str, mutating: bool) -> anyhow::Error {
    if !mutating {
        return anyhow::anyhow!("{cause}");
    }
    anyhow::anyhow!(
        "{cause}; the request had already been sent, so the outcome is unknown — {}",
        farhelm_proto::AGENT_MUTATION_UNKNOWN_REMEDY
    )
}

/// Which reply shape a verb must be answered with.
///
/// A retained expectation, because the protocol's `reply` tag is only
/// useful to a client that remembers what it asked. The relay hands a
/// response back by `req_id` across two hops and nothing on either hop
/// re-checks the shape, so this is the only place a mismatch can be caught.
///
/// `Session` is the rename reply shape, so this check confirms the helm
/// answered with the kind of payload that command promises. Empty replies
/// need the same separation: accepting `Stopped` for `Prompt` would claim
/// delivery merely because an unrelated action also returns no fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReplyKind {
    UrlOpened,
    Notified,
    Hosts,
    Sessions,
    Agents,
    Templates,
    Session,
    Restarted,
    Stopped,
    Prompted,
    Deleted,
    Created,
    TemplateWritten,
    TemplateDeleted,
    HostEdited,
    HostAddAccepted,
    HostRemoved,
}

impl ReplyKind {
    fn of_verb(verb: &farhelm_proto::AgentVerb) -> ReplyKind {
        match verb {
            farhelm_proto::AgentVerb::Hosts {} => ReplyKind::Hosts,
            farhelm_proto::AgentVerb::Sessions {} => ReplyKind::Sessions,
            farhelm_proto::AgentVerb::Agents {} => ReplyKind::Agents,
            farhelm_proto::AgentVerb::Templates {} => ReplyKind::Templates,
            farhelm_proto::AgentVerb::OpenUrl { .. } => ReplyKind::UrlOpened,
            farhelm_proto::AgentVerb::Notify { .. } => ReplyKind::Notified,
            farhelm_proto::AgentVerb::Rename { .. } => ReplyKind::Session,
            farhelm_proto::AgentVerb::Stop { .. } => ReplyKind::Stopped,
            farhelm_proto::AgentVerb::Prompt { .. } => ReplyKind::Prompted,
            farhelm_proto::AgentVerb::Delete { .. } => ReplyKind::Deleted,
            farhelm_proto::AgentVerb::Restart { .. } => ReplyKind::Restarted,
            // `Created`, not `Session`: the two payloads are identical and
            // the tag is the only thing separating "a row that did not
            // exist" from "the row you changed". Checking it here is what
            // stops this CLI printing an EXISTING session's id as though
            // it had just created one — a target an agent might then go on
            // to stop.
            farhelm_proto::AgentVerb::Create { .. }
            | farhelm_proto::AgentVerb::CreateEnvironment { .. }
            | farhelm_proto::AgentVerb::Clone { .. } => ReplyKind::Created,
            farhelm_proto::AgentVerb::TemplateCreate { .. }
            | farhelm_proto::AgentVerb::TemplateEdit { .. } => ReplyKind::TemplateWritten,
            farhelm_proto::AgentVerb::TemplateDelete { .. } => ReplyKind::TemplateDeleted,
            farhelm_proto::AgentVerb::HostAdd { .. } => ReplyKind::HostAddAccepted,
            farhelm_proto::AgentVerb::HostEdit { .. } => ReplyKind::HostEdited,
            farhelm_proto::AgentVerb::HostRemove { .. } => ReplyKind::HostRemoved,
        }
    }

    fn of(reply: &AgentReply) -> ReplyKind {
        match reply {
            AgentReply::Hosts { .. } => ReplyKind::Hosts,
            AgentReply::Sessions { .. } => ReplyKind::Sessions,
            AgentReply::Agents { .. } => ReplyKind::Agents,
            AgentReply::Templates { .. } => ReplyKind::Templates,
            AgentReply::UrlOpened {} => ReplyKind::UrlOpened,
            AgentReply::Notified {} => ReplyKind::Notified,
            AgentReply::Session { .. } => ReplyKind::Session,
            AgentReply::Restarted { .. } => ReplyKind::Restarted,
            AgentReply::Stopped {} => ReplyKind::Stopped,
            AgentReply::Prompted {} => ReplyKind::Prompted,
            AgentReply::Deleted { .. } => ReplyKind::Deleted,
            AgentReply::Created { .. } => ReplyKind::Created,
            AgentReply::TemplateWritten { .. } => ReplyKind::TemplateWritten,
            AgentReply::TemplateDeleted {} => ReplyKind::TemplateDeleted,
            AgentReply::HostAddAccepted { .. } => ReplyKind::HostAddAccepted,
            AgentReply::HostEdited { .. } => ReplyKind::HostEdited,
            AgentReply::HostRemoved {} => ReplyKind::HostRemoved,
        }
    }

    /// What this reply shape is CALLED in an error a user reads.
    ///
    /// A noun phrase for the reply itself, not for the verb that asked for
    /// it: the mismatch message names two of these and has no idea which
    /// one was the request, so anything verb-flavored reads backwards half
    /// the time.
    fn noun(self) -> &'static str {
        match self {
            ReplyKind::Hosts => "hosts listing",
            ReplyKind::Sessions => "sessions listing",
            ReplyKind::Agents => "agents listing",
            ReplyKind::Templates => "templates listing",
            ReplyKind::UrlOpened => "opened link confirmation",
            ReplyKind::Notified => "notification confirmation",
            ReplyKind::Session => "session row",
            ReplyKind::Restarted => "restarted session row",
            ReplyKind::Stopped => "stop confirmation",
            ReplyKind::Prompted => "prompt delivery confirmation",
            ReplyKind::Deleted => "session delete confirmation",
            // "created", not "new": the whole point of this noun is to
            // read differently from `Session`'s in a message that names
            // both, and a reader who sees "session row" against "created
            // session row" can tell which end of the mismatch is which.
            ReplyKind::Created => "created session row",
            ReplyKind::TemplateWritten => "written template",
            ReplyKind::TemplateDeleted => "template delete confirmation",
            ReplyKind::HostAddAccepted => "accepted host addition",
            ReplyKind::HostEdited => "edited host",
            ReplyKind::HostRemoved => "host remove confirmation",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::ffi::OsStringExt;

    /// A template can hide a recipe until the helm resolves it. Explicit
    /// fleet placement and spawn rule out a build even with a template.
    #[farhelm_testtrace::test]
    fn approval_notice_depends_on_possible_environment_build() {
        use farhelm_proto::AgentVerb;
        for advice in [
            "up to 9 minutes",
            "up to 30 more minutes",
            "the build continues",
            "farhelm agent sessions",
        ] {
            assert!(ENVIRONMENT_NOTICE.contains(advice), "missing {advice:?}");
        }
        let create = |host, templates, spawn| AgentVerb::Create {
            host,
            templates,
            edits: Default::default(),
            conversation: None,
            intent_key: None,
            confirm_yolo: false,
            spawn,
        };
        let clone = |host| AgentVerb::Clone {
            source_session_id: None,
            host,
            cwd: None,
            title: None,
            intent_key: None,
            confirm_yolo: false,
        };
        let templates = || vec!["work".into()];
        let host = || Some("fleet".into());
        for verb in [
            AgentVerb::CreateEnvironment {
                recipe: "build".into(),
                container_host: None,
                templates: vec![],
                edits: Default::default(),
            },
            clone(None),
            create(None, templates(), None),
        ] {
            assert_eq!(approval_notice(&verb), ENVIRONMENT_NOTICE, "{verb:?}");
        }
        for verb in [
            clone(host()),
            create(None, vec![], None),
            create(host(), templates(), None),
            create(host(), vec![], None),
            create(
                None,
                templates(),
                Some(farhelm_proto::SpawnPlacement {
                    inherit_agent: false,
                    inherited_launch: None,
                }),
            ),
            AgentVerb::Restart {
                session_id: None,
                stop_if_running: false,
            },
        ] {
            assert_eq!(approval_notice(&verb), APPROVAL_NOTICE, "{verb:?}");
        }
    }

    /// A complete, well-formed session environment.
    fn full_env() -> SessionEnv {
        SessionEnv {
            session_id: Some("s-1".into()),
            token: Some("secret".into()),
            socket: Some("/state/supervisor.sock".into()),
        }
    }

    /// A value no UTF-8 decoder accepts.
    fn not_utf8() -> OsString {
        OsString::from_vec(vec![0x66, 0xff, 0x6f])
    }

    /// Spec: the hook log path computed from a session's environment is the
    /// file the supervisor's delete removes for that session.
    ///
    /// Why: delete ignores a missing file, so if the writer and the deleter
    /// ever disagreed, hook logs would pile up with nothing failing. The
    /// file name comes from the shared `hook_log_path`; this pins the one
    /// assumption left on this side, that the state directory is the
    /// socket's parent, against the supervisor's own `socket_path`.
    #[farhelm_testtrace::test]
    fn the_hook_log_is_the_file_the_supervisor_deletes() {
        let state_dir = std::path::Path::new("/state");
        let env = SessionEnv {
            socket: Some(
                farhelm_supervisor::service::Supervisor::socket_path(state_dir).into_os_string(),
            ),
            ..full_env()
        };
        assert_eq!(env.hook_log(), Some(hook_log_path(state_dir, "s-1")));
    }

    /// Spec: the hook log sits in `hook-log/<session>.log` beside the
    /// socket, and needs only the id and the socket.
    ///
    /// The token-less half is the reason the two hook readings are separate
    /// at all: a session whose credential is missing is precisely the one
    /// whose only diagnostic is this log, so losing the path whenever the
    /// credential is incomplete would erase the evidence of the failure.
    #[farhelm_testtrace::test]
    fn the_hook_log_needs_only_the_id_and_socket() {
        let expected = Some(PathBuf::from("/state/hook-log/s-1.log"));
        assert_eq!(full_env().hook_log(), expected);
        let tokenless = SessionEnv {
            token: None,
            ..full_env()
        };
        assert_eq!(tokenless.hook_log(), expected);
        assert!(tokenless.hook_credential().is_none());
        assert!(
            SessionEnv {
                socket: None,
                ..full_env()
            }
            .hook_log()
            .is_none()
        );
    }

    /// A launch-local destination survives Muse's scrub and takes precedence over inherited values.
    /// Resolve both the file and the report together so a partial destination cannot mix two sessions.
    #[farhelm_testtrace::test]
    fn the_hook_uses_a_complete_explicit_pair_before_its_environment() {
        let id = OsStr::new("muse-session");
        let socket = Path::new("/muse state/supervisor.sock");
        for env in [SessionEnv::default(), full_env()] {
            let (credential, log) = env.hook_inputs(Some(id), Some(socket));
            let credential = credential.expect("the pair supplies the report destination");
            assert_eq!(credential.session_id, "muse-session");
            assert_eq!(credential.state_dir, Path::new("/muse state"));
            assert_eq!(
                log.unwrap(),
                Path::new("/muse state/hook-log/muse-session.log")
            );
        }
        for (id, socket) in [(Some(id), None), (None, Some(socket))] {
            let (credential, log) = SessionEnv::default().hook_inputs(id, socket);
            assert!(credential.is_none() && log.is_none());
            let (credential, log) = full_env().hook_inputs(id, socket);
            assert_eq!(credential.unwrap().session_id, "s-1");
            assert_eq!(log.unwrap(), Path::new("/state/hook-log/s-1.log"));
        }
    }

    /// A malformed explicit id or a non-UTF-8 socket cannot name the report or the log. The pair is authoritative even
    /// if a valid, unrelated launch environment was inherited.
    #[farhelm_testtrace::test]
    fn a_malformed_explicit_hook_pair_is_silent() {
        let socket = Path::new("/muse state/supervisor.sock");
        let unreadable = Path::new("/state").join(not_utf8()).join("supervisor.sock");
        for (id, socket) in [
            ("other/session", socket),
            ("muse-session", unreadable.as_path()),
        ] {
            let (credential, log) = full_env().hook_inputs(Some(OsStr::new(id)), Some(socket));
            assert!(credential.is_none() && log.is_none());
        }
    }

    /// Spec: the hook reports only with all three values, drops its report
    /// beside the socket, and treats a non-UTF-8 value as absent rather than
    /// failing.
    ///
    /// A hook runs inside the agent's own tool loop, so a hard error there
    /// is an error the user sees in their agent; absence is the one answer
    /// that keeps it silent.
    #[farhelm_testtrace::test]
    fn the_hook_credential_needs_all_three_readable_values() {
        let credential = full_env().hook_credential().expect("complete env");
        assert_eq!(credential.session_id, "s-1");
        assert_eq!(credential.state_dir, PathBuf::from("/state"));
        let tokenless = SessionEnv {
            token: None,
            ..full_env()
        };
        assert!(
            tokenless.hook_credential().is_none(),
            "a launch without its token is not one to report for"
        );
        let garbled = SessionEnv {
            session_id: Some(not_utf8()),
            ..full_env()
        };
        assert!(garbled.hook_credential().is_none());
        assert!(garbled.hook_log().is_none());
    }

    /// Spec: `dial` refuses an incomplete environment with an error naming
    /// what is wrong, and a token-less session is told to restart. An
    /// ordinary terminal should get session guidance instead of a variable to set.
    ///
    /// `tests/spawn_cli.rs` pins these through the built binary for
    /// `farhelm spawn`; this pins the shared validation directly, so the
    /// `agent` path that also depends on it is covered without a process.
    #[farhelm_testtrace::test]
    fn dial_refuses_incomplete_environments_by_name() {
        let error = |env: SessionEnv| env.dial("farhelm spawn").unwrap_err().to_string();
        let outside = error(SessionEnv::default());
        assert!(outside.contains("farhelm spawn works only inside a session started by Farhelm"));
        assert!(!outside.contains(SUPERVISOR_SOCK_ENV_VAR));
        assert!(
            error(SessionEnv {
                token: None,
                ..full_env()
            })
            .contains("must be restarted before running farhelm spawn")
        );
        assert!(
            error(SessionEnv {
                socket: None,
                ..full_env()
            })
            .contains(SUPERVISOR_SOCK_ENV_VAR)
        );
        assert!(
            error(SessionEnv {
                token: Some(not_utf8()),
                ..full_env()
            })
            .contains(SESSION_TOKEN_ENV_VAR)
        );
        let dial = full_env().dial("farhelm spawn").expect("complete env");
        assert_eq!(dial.session_id, "s-1");
    }
}
