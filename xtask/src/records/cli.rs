//! Command-line parsing for `records`, hand-rolled to keep the tool's build small.
//!
//! The grammar is `[--config <path>] <command> ...` with four commands. Everything wrong with the command line,
//! including a malformed record name, is a usage error (exit 2) found here, before the config is read.

use std::path::PathBuf;
use std::time::Duration;

use super::Failure;
use super::names::RecordName;
use super::settings::{Assignment, Scope};

/// `records --help` output.
pub const USAGE: &str = "\
usage: cargo xtask records [--config <path>] <command> ...

commands:
  path <name>                  sync this slot's clone, print the record's directory (creating it)
  push <name>... -m <message>  commit exactly the named records' directories and push them, without force
  backup --dest <dir>          fetch every branch of the records repo into the bare repo <dir>
  settings                     print the settings that apply to this checkout's slot
  settings all                 print everyone's settings (works in any checkout)
  settings set <scope> <key>=<value>...
                               change settings (works in any checkout) and print everyone's
  settings wait [--max-wait <seconds>]
                               return once this slot is not paused; exit 10 when --max-wait ran out first

record names: plan/<slug>, executor, landing, round/<n>
settings scopes: all, executors, exec-<N>, landing
settings: paused=true|false, boats=<count>, boat_size=large|xlarge, test_worker=true|false; `default` as a value
  removes the key
The default config is ~/.fh-records/config. Exit status: 0 success, 1 failed or refused, 2 usage error.
";

/// How often `settings wait` looks, unless `--interval` says otherwise: the plans watcher's own pace.
const WAIT_INTERVAL: Duration = Duration::from_secs(300);

/// A parsed command line.
#[derive(Debug, PartialEq, Eq)]
pub enum Parsed {
    Help,
    Run(Invocation),
}

/// A command to run and the config it should read (`None`: the default path).
#[derive(Debug, PartialEq, Eq)]
pub struct Invocation {
    pub config: Option<PathBuf>,
    pub command: Command,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Path {
        name: RecordName,
    },
    Push {
        names: Vec<RecordName>,
        message: String,
    },
    Backup {
        dest: PathBuf,
    },
    /// `settings`: what applies to the calling slot.
    SettingsShow,
    /// `settings all`: what applies to everyone.
    SettingsOverview,
    SettingsSet {
        scope: Scope,
        assignments: Vec<Assignment>,
    },
    /// `settings wait`: block while the calling slot is paused. No `max_wait` means wait as long as it takes.
    SettingsWait {
        interval: Duration,
        max_wait: Option<Duration>,
    },
}

/// Parses the arguments that follow `records`.
pub fn parse(args: &[String]) -> Result<Parsed, Failure> {
    let mut rest = args;
    let mut config = None;
    // Global options come before the command word only, so a record name or message can never be mistaken for one.
    loop {
        match rest.first().map(String::as_str) {
            Some("-h" | "--help") => return Ok(Parsed::Help),
            Some("--config") => {
                let value = rest.get(1).ok_or_else(|| usage("--config needs a path"))?;
                config = Some(PathBuf::from(value));
                rest = &rest[2..];
            }
            Some(arg) if arg.starts_with("--config=") => {
                config = Some(PathBuf::from(&arg["--config=".len()..]));
                rest = &rest[1..];
            }
            _ => break,
        }
    }
    let (command, rest) = rest.split_first().ok_or_else(|| usage("missing command"))?;
    let is_help = |a: &String| a == "-h" || a == "--help";
    // `push` finds `--help` itself, because after `-m` the same word is a message, not a request for help.
    if command != "push" && rest.iter().any(is_help) {
        return Ok(Parsed::Help);
    }
    let command = match command.as_str() {
        "path" => match rest {
            [name] => Command::Path {
                name: RecordName::parse(name)?,
            },
            _ => return Err(usage("path takes exactly one record name")),
        },
        "push" => match parse_push(rest)? {
            Some(command) => command,
            None => return Ok(Parsed::Help),
        },
        "backup" => parse_backup(rest)?,
        "settings" => parse_settings(rest)?,
        other => return Err(usage(&format!("unknown command `{other}`"))),
    };
    Ok(Parsed::Run(Invocation { config, command }))
}

/// `push <name>... -m <message>`; `-m` may come before, between or after the names, once. `None` means a standalone
/// `-h`/`--help` asked for usage.
fn parse_push(args: &[String]) -> Result<Option<Command>, Failure> {
    let mut names = Vec::new();
    let mut message = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(None),
            "-m" | "--message" => {
                let value = iter.next().ok_or_else(|| usage("-m needs a message"))?;
                if message.replace(value.clone()).is_some() {
                    return Err(usage("push takes one -m message"));
                }
            }
            flag if flag.starts_with('-') => {
                return Err(usage(&format!("unknown push option `{flag}`")));
            }
            name => names.push(RecordName::parse(name)?),
        }
    }
    let message = message.ok_or_else(|| usage("push needs -m <message>"))?;
    if message.trim().is_empty() {
        return Err(usage("the push message must not be empty"));
    }
    if names.is_empty() {
        return Err(usage("push needs at least one record name"));
    }
    Ok(Some(Command::Push { names, message }))
}

/// `backup --dest <dir>`. The directory must be absolute: backup runs from a scheduler whose working directory is
/// nobody's choice, so a relative path would put the backup wherever that happens to be.
fn parse_backup(args: &[String]) -> Result<Command, Failure> {
    let dest = match args {
        [flag, dest] if flag == "--dest" => PathBuf::from(dest),
        [arg] if arg.starts_with("--dest=") => PathBuf::from(&arg["--dest=".len()..]),
        _ => return Err(usage("backup takes exactly --dest <dir>")),
    };
    if !dest.is_absolute() {
        return Err(usage(&format!(
            "backup --dest needs an absolute path, not `{}`",
            dest.display()
        )));
    }
    Ok(Command::Backup { dest })
}

/// `settings`, `settings all`, `settings set <scope> <key>=<value>...` and `settings wait`.
fn parse_settings(args: &[String]) -> Result<Command, Failure> {
    let Some((word, rest)) = args.split_first() else {
        return Ok(Command::SettingsShow);
    };
    match (word.as_str(), rest) {
        ("all", []) => Ok(Command::SettingsOverview),
        ("set", [scope, given @ ..]) if !given.is_empty() => {
            let scope = Scope::parse(scope)?;
            let mut assignments: Vec<Assignment> = Vec::new();
            for text in given {
                let assignment = Assignment::parse(text)?;
                if assignments.iter().any(|a| a.key() == assignment.key()) {
                    return Err(usage(&format!("`{}` is given twice", assignment.key())));
                }
                assignments.push(assignment);
            }
            Ok(Command::SettingsSet { scope, assignments })
        }
        ("set", _) => Err(usage(
            "settings set takes a scope and at least one <key>=<value>",
        )),
        ("wait", options) => parse_settings_wait(options),
        _ => Err(usage(
            "settings takes nothing, `all`, `set <scope> <key>=<value>...` or `wait`",
        )),
    }
}

/// `settings wait [--max-wait <seconds>] [--interval <seconds>]`. `--interval` is left out of the usage text: it
/// exists for tests, which also use 0, and a short one would only load the records repo.
fn parse_settings_wait(args: &[String]) -> Result<Command, Failure> {
    let mut interval = WAIT_INTERVAL;
    let mut max_wait = None;
    for option in args.chunks(2) {
        let seconds = option
            .get(1)
            .and_then(|v| v.parse::<u32>().ok())
            .filter(|s| *s > 0 || option[0] == "--interval")
            .map(|s| Duration::from_secs(s.into()))
            .ok_or_else(|| usage(&format!("{} needs a number of seconds", option[0])))?;
        match option[0].as_str() {
            "--max-wait" => max_wait = Some(seconds),
            "--interval" => interval = seconds,
            other => return Err(usage(&format!("unknown settings wait option `{other}`"))),
        }
    }
    Ok(Command::SettingsWait { interval, max_wait })
}

/// A usage failure whose message ends with a pointer to `--help`.
fn usage(message: &str) -> Failure {
    Failure::usage(format!("{message} (see `cargo xtask records --help`)"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn run(list: &[&str]) -> Invocation {
        match parse(&args(list)).unwrap() {
            Parsed::Run(invocation) => invocation,
            Parsed::Help => panic!("unexpected help for {list:?}"),
        }
    }

    /// The contract's command forms parse into the commands they name, with `--config` in either spelling.
    #[test]
    fn contract_forms_parse() {
        assert_eq!(
            run(&["--config", "/c", "path", "plan/x"]),
            Invocation {
                config: Some(PathBuf::from("/c")),
                command: Command::Path {
                    name: RecordName::Plan("x".into())
                },
            }
        );
        assert_eq!(
            run(&["--config=/c", "push", "executor", "plan/x", "-m", "msg"]).command,
            Command::Push {
                names: vec![RecordName::Executor, RecordName::Plan("x".into())],
                message: "msg".into()
            }
        );
        assert_eq!(
            run(&["push", "-m", "msg", "landing"]).command,
            Command::Push {
                names: vec![RecordName::Landing],
                message: "msg".into()
            }
        );
        assert_eq!(
            run(&["backup", "--dest", "/b"]).command,
            Command::Backup {
                dest: PathBuf::from("/b")
            }
        );
        assert_eq!(run(&["path", "landing"]).config, None);
    }

    /// Every malformed command line is a usage error (exit 2), so a caller can tell "you called me wrong" from "the
    /// operation failed".
    #[test]
    fn malformed_command_lines_are_usage_errors() {
        for list in [
            &[][..],
            &["--config"],
            &["frobnicate"],
            &["path"],
            &["path", "plan/x", "plan/y"],
            &["path", "plan/X"],
            &["push", "plan/x"],
            &["push", "-m", "msg"],
            &["push", "plan/x", "-m"],
            &["push", "plan/x", "-m", "  "],
            &["push", "plan/x", "-m", "a", "-m", "b"],
            &["push", "plan/x", "--force", "-m", "a"],
            &["backup"],
            &["backup", "--dest"],
            &["backup", "/b"],
            &["backup", "--dest", "relative/dir"],
            &["backup", "--dest=relative"],
            &["path", "--config", "/c", "plan/x"],
        ] {
            assert_eq!(parse(&args(list)).unwrap_err().code, 2, "{list:?}");
        }
    }

    /// Every `settings` form parses, and a half-typed one is refused as a usage error: `settings set all` with nothing
    /// to set must not pass for a request to show something.
    #[test]
    fn settings_forms() {
        assert_eq!(run(&["settings"]).command, Command::SettingsShow);
        assert_eq!(run(&["settings", "all"]).command, Command::SettingsOverview);
        assert_eq!(
            run(&["settings", "set", "all", "paused=true", "boats=2"]).command,
            Command::SettingsSet {
                scope: Scope::All,
                assignments: vec![Assignment::Paused(Some(true)), Assignment::Boats(Some(2))],
            }
        );
        assert_eq!(
            run(&["settings", "wait", "--max-wait", "60"]).command,
            Command::SettingsWait {
                interval: WAIT_INTERVAL,
                max_wait: Some(Duration::from_secs(60)),
            }
        );
        for bad in [
            &["settings", "show"][..],
            &["settings", "all", "x"],
            &["settings", "set"],
            &["settings", "set", "all"],
            &["settings", "set", "paused=true"],
            &["settings", "set", "all", "paused=true", "paused=false"],
            &["settings", "wait", "60"],
            &["settings", "wait", "--max-wait"],
            &["settings", "wait", "--max-wait", "0"],
        ] {
            assert_eq!(parse(&args(bad)).unwrap_err().code, 2, "{bad:?}");
        }
    }

    /// `--help` works anywhere, without a valid command line around it.
    #[test]
    fn help_is_recognized() {
        for list in [
            &["--help"][..],
            &["-h"],
            &["--config", "/c", "--help"],
            &["push", "--help"],
            &["push", "plan/x", "-h", "-m", "msg"],
            &["path", "--help"],
        ] {
            assert_eq!(parse(&args(list)).unwrap(), Parsed::Help, "{list:?}");
        }
    }

    /// After `-m`, `--help` is the message: an agent may well log a push whose message is a flag-like word, and turning
    /// it into a help request would silently skip the push.
    #[test]
    fn help_after_m_is_a_message() {
        assert_eq!(
            run(&["push", "plan/x", "-m", "--help"]).command,
            Command::Push {
                names: vec![RecordName::Plan("x".into())],
                message: "--help".into()
            }
        );
    }
}
