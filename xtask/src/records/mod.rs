//! `cargo xtask records`: the agent records tool.
//!
//! The plan executors and the landing monitor keep their working logs (a plan's log, an executor slot's log, the
//! monitor's log, a landing round's text files) in one shared git repository, the agent-records repo, instead of in
//! files beside their checkouts. This tool is the only way those unattended flows touch that repo: it gives each
//! caller a stable directory to write in and a push that cannot clobber anyone else's records. Attended flows
//! (triage, releases, deflake, run-all-tests) use plain git on their own clones instead; see the credential helper,
//! `scripts/records-git-credential.py`.
//!
//! # Invocation
//!
//! `cargo xtask records [--config <path>] <command> ...`, from the root of a Farhelm checkout (the alias's relative
//! paths only resolve there; the tool itself finds its checkout from any subdirectory). Exit status 0 is success, 1
//! means the operation failed or was refused (stderr says which, and the clone is left consistent), 2 is a usage error
//! (bad arguments or a malformed record name). `settings wait` adds 10: still paused when its time ran out. The default
//! config path is `~/.fh-records/config`, and `~` in config values means the process's `HOME`.
//!
//! `path`, `push` and `settings` need git 2.32 or newer and `backup` git 2.41 or newer; each refuses an older git (exit
//! 1) before it reads a token or touches a clone (`git` module, "Minimum git version").
//!
//! # Config
//!
//! A TOML file (`config` module): `remote` (any git URL or local path), an optional `token_file` (absent for a local
//! bare repo), an optional `clones_dir` (default `~/.fh-records/clones`), an optional `[artifacts]` table that only
//! `backup` reads, and `[[slot]]` entries pairing a slot name with a checkout path.
//!
//! A slot is one writer: an executor checkout (`exec-1`, `exec-2`, ...) or the landing monitor's checkout (`landing`).
//! The tool's slot is the one whose `checkout` is the nearest checkout containing the working directory. Slots whose
//! checkout does not exist are normal (the config pre-seeds more executor slots than usually run), and the tool never
//! iterates over slots to act on them: a slot's clone is created only by that slot's own first `path` or `push`.
//!
//! # Record names
//!
//! | Name          | Directory in the repo       | Who may push            |
//! | ------------- | --------------------------- | ----------------------- |
//! | `plan/<slug>` | `farhelm/plans/<slug>/`     | executor slots          |
//! | `executor`    | `farhelm/executors/<slot>/` | that executor slot only |
//! | `landing`     | `farhelm/landing/`          | the landing slot        |
//! | `round/<n>`   | `farhelm/rounds/<n>/`       | the landing slot        |
//!
//! Callers never see the `farhelm/` prefix; `executor` from the landing slot is an error (`names` module).
//!
//! # Commands
//!
//! - `path <name>` brings the slot's clone (`<clones_dir>/<slot>/`, cloned on first use) up to date with the remote
//!   and prints the record directory's absolute path, creating the directory. Any valid name may be read.
//! - `push <name>... -m <message>` brings the clone up to date the same way, then builds one commit on the remote head
//!   holding exactly the named records' directories as they are in the working tree, and pushes it to `main` without
//!   force. It prints `pushed <commit id>`, or `nothing to push` when the named directories match the remote. The
//!   commit's message ends with a `Slot: <slot>` trailer and, when this machine has a usable tailnet name, a
//!   `Host: <login>@<tailnet DNS name>` trailer saying where the slot runs (`host` module). After a successful push of
//!   `executor` or `landing`, a `log.md` over 200 KB is cut to its newest entries and pushed once more (`trim` module).
//! - `backup --dest <dir>` mints a short-lived read token through Cloudflare's REST API and fetches every branch into
//!   the bare repo at `<dir>`, refusing any non-fast-forward update. It needs no slot (`backup` module).
//! - `settings` prints the settings the maintainer gave this checkout's slot, one `key = value` line each; `settings
//!   all` prints everyone's, `settings set <scope> <key>=<value>...` changes them, and `settings wait` returns once this
//!   slot is not paused (`settings` module). They live in one file, `farhelm/settings.toml`, that any host with a
//!   write token may change, so they are read from and written to the remote directly, through a clone of their own
//!   (`<clones_dir>/settings/`), never as a slot's local edits.
//!
//! Bringing a clone up to date updates only the files the remote changed and keeps every other local edit. When a
//! remote-changed file also has a local edit, ownership decides (`clone` module): a working tree that already holds
//! the remote's version is no conflict (that is how a push the server accepted but the client saw fail heals); a path
//! whose remote changes all carry this slot's own stamp keeps the local file, since a slot cannot conflict with itself
//! (that is how the same failed push heals when the agent kept writing; it relies on slot names being unique across
//! every host sharing the repository); an overlap inside a record being pushed refuses the push and changes nothing
//! (two writers on one record); any other overlap is a stale leftover from a claim this slot no longer holds, so the
//! remote wins after the local file is copied to `.git/records-set-aside/<UTC timestamp>/<path>` and named on stderr.
//!
//! Failure messages never quote the configured remote (it is replaced with `<records remote>`, and its host with
//! `<records host>`) or the Cloudflare account id, because git quotes the URL in its errors and the messages end up in
//! logs and reports.
//!
//! # Credentials
//!
//! With `token_file` set, git child processes get `Authorization: Bearer <token>` as an HTTP header through their
//! environment, never on a command line, in the clone's config or in output (`git` module).

mod backup;
mod cli;
mod clone;
mod config;
mod error;
mod git;
mod host;
mod names;
mod remote;
mod retry;
mod settings;
mod trim;

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use cli::{Command, Parsed};
pub use error::Failure;
use git::Git;
use names::RecordName;
use settings::{Assignment, SETTINGS_PATH, Scope, Settings};

/// What the tool reads from its process: the working directory (which picks the slot and the checkout), `HOME`
/// (which `~` in the config and the default config path expand against), and the login of the user running it (the
/// first half of the `Host:` trailer).
///
/// Everything below `main` takes these as values rather than reading the process environment, so unit tests can supply
/// them directly and integration tests set them only on the child process they spawn.
pub struct Context {
    pub cwd: PathBuf,
    pub home: Option<PathBuf>,
    pub login: Option<String>,
}

impl Context {
    /// Captures the real working directory, `HOME`, and the login from `USER`, or `LOGNAME` when `USER` is unset,
    /// empty or not UTF-8 (POSIX names `LOGNAME`, BSD tradition `USER`, and an environment may set only one).
    pub fn from_process() -> Result<Self, Failure> {
        let cwd = std::env::current_dir()
            .map_err(|e| Failure::failed(format!("cannot read the working directory: {e}")))?;
        let home = std::env::var_os("HOME")
            .filter(|h| !h.is_empty())
            .map(PathBuf::from);
        let login = ["USER", "LOGNAME"]
            .into_iter()
            .find_map(|key| std::env::var(key).ok().filter(|v| !v.is_empty()));
        Ok(Self { cwd, home, login })
    }
}

/// Runs `records` with the arguments after the word `records`, reports any failure on stderr, and returns the exit
/// status the contract assigns (0, 1, 2, or 10 from `settings wait`).
pub fn main(args: &[String], context: &Context) -> u8 {
    match run(args, context) {
        Ok(()) => 0,
        Err(failure) => {
            eprintln!("records: {}", failure.message);
            failure.code
        }
    }
}

/// Parses the arguments and dispatches to the command. Argument and record-name errors are found here, before any
/// config is read or any clone is touched.
fn run(args: &[String], context: &Context) -> Result<(), Failure> {
    let invocation = match cli::parse(args)? {
        Parsed::Help => {
            print!("{}", cli::USAGE);
            return Ok(());
        }
        Parsed::Run(invocation) => invocation,
    };
    let config_path = match invocation.config {
        Some(path) => path,
        None => default_config_path(context)?,
    };
    match invocation.command {
        // The three commands agents run before each step get a second try after a wait. The others do not: the
        // maintainer runs them and wants the answer now, and `settings wait` keeps looking by itself. Every lock is
        // released when a command returns, so nobody else is held up by the wait.
        Command::Path { name } => second_try(&|| path_command(context, &config_path, &name)),
        Command::Push { names, message } => {
            second_try(&|| push_command(context, &config_path, &names, &message))
        }
        Command::SettingsShow => second_try(&|| {
            let config = config::load(&config_path, context.home.as_deref())?;
            settings_command(context, &config_path, &config, Command::SettingsShow)
                .map_err(|f| f.redact_remote(&config.remote))
        }),
        Command::Backup { dest } => backup::run_and_notify(context, &config_path, &dest),
        settings => {
            let config = config::load(&config_path, context.home.as_deref())?;
            settings_command(context, &config_path, &config, settings)
                .map_err(|f| f.redact_remote(&config.remote))
        }
    }
}

fn second_try(command: &dyn Fn() -> Result<(), Failure>) -> Result<(), Failure> {
    retry::with_second_try(command, std::thread::sleep)
}

/// The commands [`git::SLOT_COMMANDS_MIN_GIT`] applies to, as its refusal names them.
const SLOT_COMMANDS: &str = "`records path`, `records push` and `records settings`";

/// `~/.fh-records/config`, the host-wide config every slot on a host shares.
fn default_config_path(context: &Context) -> Result<PathBuf, Failure> {
    let home = context.home.as_ref().ok_or_else(|| {
        Failure::failed("HOME is not set, so there is no default config path; pass --config <path>")
    })?;
    Ok(home.join(".fh-records").join("config"))
}

/// `path <name>`: syncs the slot's clone and prints the record directory, creating it.
fn path_command(context: &Context, config_path: &Path, name: &RecordName) -> Result<(), Failure> {
    let config = config::load(config_path, context.home.as_deref())?;
    path_with(context, config_path, &config, name).map_err(|f| f.redact_remote(&config.remote))
}

fn path_with(
    context: &Context,
    config_path: &Path,
    config: &config::Config,
    name: &RecordName,
) -> Result<(), Failure> {
    let slot = config.slot_for(&context.cwd, config_path)?;
    let directory = name.directory(&slot.name)?;
    Git::require_version(git::SLOT_COMMANDS_MIN_GIT, SLOT_COMMANDS)?;
    let git = Git::new(config.read_token()?).for_remote(&config.remote);
    let clone = clone::SlotClone::open(&git, &config.clones_dir, &slot.name, &config.remote)?;
    clone.sync(&[])?;
    // Before creating anything: create_dir_all would happily create through a link to a directory elsewhere.
    clone.check_record_dir(&directory)?;
    let absolute = clone.root().join(&directory);
    fs::create_dir_all(&absolute)
        .map_err(|e| Failure::failed(format!("cannot create {}: {e}", absolute.display())))?;
    println!("{}", absolute.display());
    Ok(())
}

/// `push <name>... -m <message>`: checks every name against the slot's permissions first, then commits and pushes.
fn push_command(
    context: &Context,
    config_path: &Path,
    names: &[RecordName],
    message: &str,
) -> Result<(), Failure> {
    let config = config::load(config_path, context.home.as_deref())?;
    push_with(context, config_path, &config, names, message)
        .map_err(|f| f.redact_remote(&config.remote))
}

fn push_with(
    context: &Context,
    config_path: &Path,
    config: &config::Config,
    names: &[RecordName],
    message: &str,
) -> Result<(), Failure> {
    let slot = config.slot_for(&context.cwd, config_path)?;
    // The permission check comes before the token is read or the clone is opened, so a refused push has no effect
    // at all, not even creating the slot's clone.
    let mut directories = Vec::new();
    let mut logs = Vec::new();
    for name in names {
        name.check_push(&slot.name)?;
        let directory = name.directory(&slot.name)?;
        if !directories.contains(&directory) {
            logs.extend(trim::Layout::of(name).map(|layout| (directory.clone(), layout)));
            directories.push(directory);
        }
    }
    Git::require_version(git::SLOT_COMMANDS_MIN_GIT, SLOT_COMMANDS)?;
    // Looked up once per push, before the retry loop: every attempt's commit names the same host, and a slow lookup
    // (bounded by its timeout) is paid at most once. A refused push above never gets this far.
    let host = host::detect(
        context.login.as_deref(),
        OsStr::new(host::TAILSCALE),
        host::LOOKUP_TIMEOUT,
    );
    let git = Git::new(config.read_token()?).for_remote(&config.remote);
    let clone = clone::SlotClone::open(&git, &config.clones_dir, &slot.name, &config.remote)?;
    match clone.push(&directories, message, &slot.name, host.as_ref())? {
        clone::PushOutcome::NothingToPush => println!("nothing to push"),
        clone::PushOutcome::Pushed(commit) => println!("pushed {commit}"),
    }
    // The push has succeeded, and callers take exit 1 to mean it has not, so a log that cannot be trimmed is only
    // reported, and the next push tries again.
    for (directory, layout) in &logs {
        if let Err(failure) = clone.trim_log(directory, *layout, &slot.name, host.as_ref()) {
            eprintln!(
                "records: the push succeeded, but {}",
                failure.redact_remote(&config.remote).message
            );
        }
    }
    Ok(())
}

/// How many looks in a row may fail before `settings wait` gives up. At the default interval that is about an hour of
/// an unreachable remote, each look already retrying for a minute by itself.
const WAIT_MAX_FAILURES: u32 = 12;

/// The `settings` commands. Showing and waiting are about the calling slot; the overview and `set` need none, so the
/// maintainer can run them from any checkout on a host with a records config.
fn settings_command(
    context: &Context,
    config_path: &Path,
    config: &config::Config,
    command: Command,
) -> Result<(), Failure> {
    match command {
        Command::SettingsShow => {
            let slot = config.slot_for(&context.cwd, config_path)?;
            print!("{}", read_settings(config)?.effective(&slot.name).lines());
            Ok(())
        }
        Command::SettingsOverview => {
            print!("{}", read_settings(config)?.overview());
            Ok(())
        }
        Command::SettingsSet { scope, assignments } => {
            print!("{}", set_settings(context, config, &scope, &assignments)?);
            Ok(())
        }
        Command::SettingsWait { interval, max_wait } => {
            let slot = config.slot_for(&context.cwd, config_path)?;
            wait_until_unpaused(config, &slot.name, interval, max_wait)
        }
        Command::Path { .. } | Command::Push { .. } | Command::Backup { .. } => {
            unreachable!("`run` dispatches every other command itself")
        }
    }
}

/// The settings on the remote right now. The clone's lock is held only for the read.
fn read_settings(config: &config::Config) -> Result<Settings, Failure> {
    Git::require_version(git::SLOT_COMMANDS_MIN_GIT, SLOT_COMMANDS)?;
    let git = Git::new(config.read_token()?).for_remote(&config.remote);
    let clone = open_settings_clone(&git, config)?;
    Settings::parse(clone.remote_file(SETTINGS_PATH)?.as_deref())
}

fn open_settings_clone<'g>(
    git: &'g Git,
    config: &config::Config,
) -> Result<clone::SlotClone<'g>, Failure> {
    clone::SlotClone::open(
        git,
        &config.clones_dir,
        clone::SETTINGS_CLONE,
        &config.remote,
    )
}

/// Applies the assignments to whatever the remote holds and returns the resulting overview.
fn set_settings(
    context: &Context,
    config: &config::Config,
    scope: &Scope,
    assignments: &[Assignment],
) -> Result<String, Failure> {
    Git::require_version(git::SLOT_COMMANDS_MIN_GIT, SLOT_COMMANDS)?;
    let host = host::detect(
        context.login.as_deref(),
        OsStr::new(host::TAILSCALE),
        host::LOOKUP_TIMEOUT,
    );
    let git = Git::new(config.read_token()?).for_remote(&config.remote);
    let clone = open_settings_clone(&git, config)?;
    let changed =
        clone.edit_remote_file(SETTINGS_PATH, "change settings", host.as_ref(), |text| {
            let mut settings = Settings::parse(text)?;
            settings.set(scope, assignments)?;
            Ok(settings.render())
        })?;
    if !changed {
        eprintln!("records: the settings already said that; nothing changed");
    }
    // A fresh fetch, so that what is printed is what agents will read.
    let settings = clone
        .remote_file(SETTINGS_PATH)
        .and_then(|text| Settings::parse(text.as_deref()))
        .map_err(|failure| {
            failure.context("the settings are as you asked, but reading them back failed")
        })?;
    Ok(settings.overview())
}

/// Blocks until `slot` is not paused, then prints `unpaused`. A paused agent runs this in the background and is woken
/// by its exit, so that waiting out a pause costs no model turns.
///
/// Prints `still paused` and exits 10 when `max_wait` runs out first. A look that fails is tried again at the next
/// interval, since a pause can outlast a remote's outage, but `WAIT_MAX_FAILURES` in a row end the wait with the last
/// failure: a revoked token would otherwise leave the agent asleep for good. For the same reason a bounded wait whose
/// last look failed ends with that failure and not as `still paused`: its caller only starts it again, and a new wait
/// counts from zero.
fn wait_until_unpaused(
    config: &config::Config,
    slot: &str,
    interval: Duration,
    max_wait: Option<Duration>,
) -> Result<(), Failure> {
    let start = Instant::now();
    let mut failures = 0;
    let mut announced = false;
    loop {
        let last = read_settings(config);
        let left = max_wait.map(|max| max.saturating_sub(start.elapsed()));
        match last {
            Ok(settings) if !settings.effective(slot).paused => {
                println!("unpaused");
                return Ok(());
            }
            Ok(_) => {
                failures = 0;
                if !std::mem::replace(&mut announced, true) {
                    eprintln!("records: paused; waiting to be unpaused");
                }
            }
            Err(failure) => {
                failures += 1;
                if failures >= WAIT_MAX_FAILURES || left == Some(Duration::ZERO) {
                    return Err(failure.context("waiting for the pause to end"));
                }
            }
        }
        if left == Some(Duration::ZERO) {
            return Err(Failure {
                message: "still paused".to_string(),
                code: 10,
                temporary: false,
            });
        }
        std::thread::sleep(left.map_or(interval, |left| left.min(interval)));
    }
}
