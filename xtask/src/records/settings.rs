//! The fleet settings: a small file in the records repo through which the maintainer steers every executor and the
//! landing monitor without messaging each agent.
//!
//! The file is `farhelm/settings.toml`. Agents read it between units of work (before a pick, before a landing round),
//! so a change takes effect at the next such boundary and never interrupts anything:
//!
//! ```toml
//! [executors]            # every executor
//! paused = false
//! boats = 0
//! boat_size = "large"
//! test_worker = false
//!
//! [executor.exec-1]      # one executor; each key given here overrides [executors]
//! boats = 2
//!
//! [landing]              # the landing monitor
//! test_worker = true
//! ```
//!
//! - `paused`: take no new plan or round. Work already started is finished.
//! - `boats`: how many boat sandboxes the agent may use at once for builds and tests (`.agents/boat.md`).
//! - `boat_size`: the size of those boats, `large` or `xlarge`. A key of its own rather than part of `boats`, so that
//!   either can be changed, and inherited, without restating the other. It allows no boats by itself.
//! - `test_worker`: whether the agent uses the SSH test worker for builds and tests (`.agents/test-worker.md`).
//!
//! A missing file or key means the default: not paused, no boats (`large` ones once some are
//! allowed), no test worker.
//!
//! The file belongs to this tool: [`Settings::render`] rewrites it whole, so comments added by hand do not survive the
//! next `settings set`. The settings are deliberately a fixed set of typed keys and not free text, so that an agent
//! never has to interpret what the maintainer may have meant.
//!
//! # Unknown keys
//!
//! Each checkout runs the tool version it was built from, so an older tool will meet a file a newer one wrote. Reading
//! skips keys it does not know (a new setting must not stop every agent that has not updated yet). Writing refuses
//! them, because rewriting the file would silently delete the newer tool's setting.
//!
//! A new value of a known key gets no such treatment: a [`BoatSize`] added later is an error to older tools, so it must
//! not be set before every agent's checkout knows it.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::Deserialize;

use super::Failure;
use super::config::toml_error_message;
use super::names::LANDING_SLOT;

/// The settings file's path in the records repo.
pub const SETTINGS_PATH: &str = "farhelm/settings.toml";

/// The most boats one agent may be given. Far above any sensible value; it exists to catch a slipped digit, since each
/// boat costs money.
const MAX_BOATS: u32 = 32;

/// A boat's machine size, spelled in the file and on the command line as `boat new --type` spells it. Boat's smaller
/// sizes are left out: they are too slow for this project's builds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BoatSize {
    /// What `scripts/boat/boat-tests.ts` uses when it is given no `--type`.
    #[default]
    Large,
    /// Needs a bigger boat.dev plan than `Large`. Nothing here checks the account: boat refuses the start instead.
    Xlarge,
}

impl std::fmt::Display for BoatSize {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Large => "large",
            Self::Xlarge => "xlarge",
        })
    }
}

/// The comment every rendered file starts with, for whoever opens it with plain git.
const HEADER: &str = "\
# Settings for the plan executors and the landing monitor, read between plans and between landing rounds.
# Change them with `cargo xtask records settings set`, which rewrites this file.
";

/// Settings given for one scope; `None` means the scope leaves the key to whatever it inherits from.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Partial {
    paused: Option<bool>,
    boats: Option<u32>,
    boat_size: Option<BoatSize>,
    test_worker: Option<bool>,
    /// Keys this version does not know, kept only so that a write can refuse them.
    #[serde(flatten)]
    unknown: BTreeMap<String, toml::Value>,
}

/// The whole file.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Settings {
    #[serde(default)]
    executors: Partial,
    #[serde(default)]
    executor: BTreeMap<String, Partial>,
    #[serde(default)]
    landing: Partial,
    #[serde(flatten)]
    unknown: BTreeMap<String, toml::Value>,
}

/// What applies to one agent once overrides and defaults are resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Effective {
    pub paused: bool,
    pub boats: u32,
    pub boat_size: BoatSize,
    pub test_worker: bool,
}

/// Whom a `settings set` addresses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    /// Every executor and the landing monitor, single-executor overrides of the same keys included.
    All,
    /// The value executors have unless they are overridden one by one.
    Executors,
    /// One executor slot.
    Executor(String),
    Landing,
}

/// One `key=value` of a `settings set`. A `None` value (`key=default`) removes the key from the scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Assignment {
    Paused(Option<bool>),
    Boats(Option<u32>),
    BoatSize(Option<BoatSize>),
    TestWorker(Option<bool>),
}

impl Scope {
    /// Parses `all`, `executors`, `landing` or `exec-<N>`. Only the conventional slot names are taken, because this
    /// host's config cannot vouch for slots on other hosts and a mistyped name would otherwise be saved and then apply
    /// to nobody.
    pub fn parse(text: &str) -> Result<Self, Failure> {
        match text {
            "all" => Ok(Self::All),
            "executors" => Ok(Self::Executors),
            "landing" => Ok(Self::Landing),
            _ if is_executor_name(text) => Ok(Self::Executor(text.to_string())),
            _ => Err(Failure::usage(format!(
                "`{text}` is not a settings scope (expected all, executors, exec-<N> or landing)"
            ))),
        }
    }
}

/// `exec-<N>`, with `<N>` a positive number without leading zeros so that a slot has one spelling.
fn is_executor_name(text: &str) -> bool {
    text.strip_prefix("exec-").is_some_and(|n| {
        !n.is_empty() && !n.starts_with('0') && n.chars().all(|c| c.is_ascii_digit())
    })
}

impl Assignment {
    pub fn parse(text: &str) -> Result<Self, Failure> {
        let bad = |why: &str| Failure::usage(format!("`{text}`: {why}"));
        let (key, value) = text
            .split_once('=')
            .ok_or_else(|| bad("expected <key>=<value>"))?;
        let switch = || match value {
            "true" => Ok(Some(true)),
            "false" => Ok(Some(false)),
            "default" => Ok(None),
            _ => Err(bad("the value must be true, false or default")),
        };
        match key {
            "paused" => Ok(Self::Paused(switch()?)),
            "test_worker" => Ok(Self::TestWorker(switch()?)),
            "boats" if value == "default" => Ok(Self::Boats(None)),
            "boats" => match value.parse::<u32>() {
                Ok(n) if n <= MAX_BOATS => Ok(Self::Boats(Some(n))),
                _ => Err(bad(&format!(
                    "the value must be a number from 0 to {MAX_BOATS}, or default"
                ))),
            },
            "boat_size" => match value {
                "large" => Ok(Self::BoatSize(Some(BoatSize::Large))),
                "xlarge" => Ok(Self::BoatSize(Some(BoatSize::Xlarge))),
                "default" => Ok(Self::BoatSize(None)),
                _ => Err(bad("the value must be large, xlarge or default")),
            },
            _ => Err(bad(
                "unknown setting (expected paused, boats, boat_size or test_worker)",
            )),
        }
    }

    fn apply(&self, to: &mut Partial) {
        match self {
            Self::Paused(value) => to.paused = *value,
            Self::Boats(value) => to.boats = *value,
            Self::BoatSize(value) => to.boat_size = *value,
            Self::TestWorker(value) => to.test_worker = *value,
        }
    }

    /// The setting's name in the file and on the command line.
    pub fn key(&self) -> &'static str {
        match self {
            Self::Paused(_) => "paused",
            Self::Boats(_) => "boats",
            Self::BoatSize(_) => "boat_size",
            Self::TestWorker(_) => "test_worker",
        }
    }

    /// The same key with its value removed.
    fn cleared(&self) -> Self {
        match self {
            Self::Paused(_) => Self::Paused(None),
            Self::Boats(_) => Self::Boats(None),
            Self::BoatSize(_) => Self::BoatSize(None),
            Self::TestWorker(_) => Self::TestWorker(None),
        }
    }
}

impl Partial {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// This scope's values, falling back to `base` and then to the defaults.
    fn over(&self, base: &Partial) -> Effective {
        Effective {
            paused: self.paused.or(base.paused).unwrap_or(false),
            boats: self.boats.or(base.boats).unwrap_or(0),
            boat_size: self.boat_size.or(base.boat_size).unwrap_or_default(),
            test_worker: self.test_worker.or(base.test_worker).unwrap_or(false),
        }
    }

    fn render(&self, table: &str, out: &mut String) {
        let _ = write!(out, "\n[{table}]\n");
        if let Some(paused) = self.paused {
            let _ = writeln!(out, "paused = {paused}");
        }
        if let Some(boats) = self.boats {
            let _ = writeln!(out, "boats = {boats}");
        }
        if let Some(boat_size) = self.boat_size {
            let _ = writeln!(out, "boat_size = \"{boat_size}\"");
        }
        if let Some(test_worker) = self.test_worker {
            let _ = writeln!(out, "test_worker = {test_worker}");
        }
    }
}

impl Settings {
    /// Reads the file's text; `None` (no such file yet) is all defaults. A known key with a value of the wrong type is
    /// an error rather than a default: guessing could unpause an agent the maintainer meant to stop.
    pub fn parse(text: Option<&str>) -> Result<Self, Failure> {
        let text = text.unwrap_or_default();
        toml::from_str(text).map_err(|e| {
            Failure::failed(format!(
                "the settings file {SETTINGS_PATH} in the records repo is not valid, {}; it has to be fixed with plain \
                 git (.agents/agent-records.md, \"Settings\")",
                toml_error_message(text, &e)
            ))
        })
    }

    /// What applies to the agent in `slot`: the landing monitor for the landing slot, an executor for any other.
    pub fn effective(&self, slot: &str) -> Effective {
        if slot == LANDING_SLOT {
            return self.landing.over(&Partial::default());
        }
        match self.executor.get(slot) {
            Some(own) => own.over(&self.executors),
            None => self.executors.over(&Partial::default()),
        }
    }

    /// Applies one `settings set`. Fails, changing nothing, when the file holds keys this version does not know
    /// ("Unknown keys" in the module docs).
    pub fn set(&mut self, scope: &Scope, assignments: &[Assignment]) -> Result<(), Failure> {
        let unknown: Vec<&str> = [&self.executors, &self.landing]
            .into_iter()
            .chain(self.executor.values())
            .flat_map(|p| p.unknown.keys())
            .chain(self.unknown.keys())
            .map(String::as_str)
            .collect();
        if !unknown.is_empty() {
            return Err(Failure::failed(format!(
                "the settings file has keys this version of the tool does not know ({}), and rewriting it would \
                 delete them; run this from a checkout on the latest main",
                unknown.join(", ")
            )));
        }
        for assignment in assignments {
            match scope {
                Scope::All => {
                    assignment.apply(&mut self.executors);
                    assignment.apply(&mut self.landing);
                    for own in self.executor.values_mut() {
                        assignment.cleared().apply(own);
                    }
                }
                Scope::Executors => assignment.apply(&mut self.executors),
                Scope::Executor(slot) => {
                    assignment.apply(self.executor.entry(slot.clone()).or_default());
                }
                Scope::Landing => assignment.apply(&mut self.landing),
            }
        }
        self.executor.retain(|_, own| !own.is_empty());
        Ok(())
    }

    /// The file's canonical text.
    pub fn render(&self) -> String {
        let mut out = HEADER.to_string();
        self.executors.render("executors", &mut out);
        for (slot, own) in &self.executor {
            own.render(&format!("executor.{slot}"), &mut out);
        }
        self.landing.render("landing", &mut out);
        out
    }

    /// The overview `settings` prints for a person: what applies to executors in general, to each executor with values
    /// of its own, and to the monitor. Resolved values are shown rather than the file, so an override that keeps one
    /// executor running through a pause of the others is visible.
    pub fn overview(&self) -> String {
        let mut rows = vec![(
            "executors".to_string(),
            self.executors.over(&Partial::default()),
        )];
        rows.extend(
            self.executor
                .keys()
                .map(|slot| (slot.clone(), self.effective(slot))),
        );
        rows.push((LANDING_SLOT.to_string(), self.effective(LANDING_SLOT)));
        rows.iter().fold(String::new(), |mut out, (name, e)| {
            let _ = writeln!(
                out,
                "{name:<10} paused={} boats={} boat_size={} test_worker={}",
                e.paused, e.boats, e.boat_size, e.test_worker
            );
            out
        })
    }
}

impl Effective {
    /// One `key = value` line per setting, the form agents read.
    pub fn lines(&self) -> String {
        format!(
            "paused = {}\nboats = {}\nboat_size = {}\ntest_worker = {}\n",
            self.paused, self.boats, self.boat_size, self.test_worker
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Resolved settings with the default boat size.
    fn effective(paused: bool, boats: u32, test_worker: bool) -> Effective {
        Effective {
            paused,
            boats,
            boat_size: BoatSize::Large,
            test_worker,
        }
    }

    fn set(settings: &mut Settings, scope: &str, assignments: &[&str]) {
        let assignments: Vec<Assignment> = assignments
            .iter()
            .map(|a| Assignment::parse(a).unwrap())
            .collect();
        settings
            .set(&Scope::parse(scope).unwrap(), &assignments)
            .unwrap();
    }

    /// Before anyone sets anything, agents must behave as they did before settings existed: running, and local only.
    #[test]
    fn missing_file_means_defaults() {
        let settings = Settings::parse(None).unwrap();
        assert_eq!(settings.effective("exec-1"), effective(false, 0, false));
        assert_eq!(settings.effective("landing"), effective(false, 0, false));
    }

    /// One executor's own values override the shared ones key by key, and executor settings never reach the monitor.
    #[test]
    fn overrides_resolve_key_by_key() {
        let mut settings = Settings::default();
        set(&mut settings, "executors", &["boats=1", "test_worker=true"]);
        set(&mut settings, "exec-2", &["boats=3"]);
        assert_eq!(settings.effective("exec-1"), effective(false, 1, true));
        assert_eq!(settings.effective("exec-2"), effective(false, 3, true));
        assert_eq!(settings.effective("landing"), effective(false, 0, false));
        set(&mut settings, "exec-2", &["boats=default"]);
        assert_eq!(settings.effective("exec-2"), effective(false, 1, true));
    }

    /// Size and count are separate settings: changing either one, for everyone or for one executor, leaves the other as
    /// it was, and a size alone allows no boats.
    #[test]
    fn boat_size_and_count_are_independent() {
        let mut settings = Settings::default();
        let of = |settings: &Settings, slot: &str| {
            let e = settings.effective(slot);
            (e.boats, e.boat_size)
        };
        set(&mut settings, "executors", &["boat_size=xlarge"]);
        assert_eq!(of(&settings, "exec-1"), (0, BoatSize::Xlarge));
        assert_eq!(of(&settings, "landing"), (0, BoatSize::Large));
        set(&mut settings, "exec-2", &["boats=3"]);
        assert_eq!(of(&settings, "exec-2"), (3, BoatSize::Xlarge));
        set(&mut settings, "exec-2", &["boat_size=large"]);
        assert_eq!(of(&settings, "exec-2"), (3, BoatSize::Large));
        set(&mut settings, "all", &["boat_size=xlarge"]);
        assert_eq!(of(&settings, "exec-2"), (3, BoatSize::Xlarge));
        assert_eq!(of(&settings, "landing"), (0, BoatSize::Xlarge));
        // `all` cleared exec-2's own size, so it follows the shared one again.
        set(&mut settings, "executors", &["boat_size=large"]);
        assert_eq!(of(&settings, "exec-2"), (3, BoatSize::Large));
        set(&mut settings, "all", &["boat_size=default"]);
        assert_eq!(of(&settings, "exec-2"), (3, BoatSize::Large));
    }

    /// `all paused=true` is the "wind everything down" switch, so an executor that was once unpaused on its own must
    /// not stay running through it. Its other overrides are none of that command's business.
    #[test]
    fn all_reaches_overridden_executors() {
        let mut settings = Settings::default();
        set(&mut settings, "exec-1", &["paused=false", "boats=2"]);
        set(&mut settings, "all", &["paused=true"]);
        assert_eq!(settings.effective("exec-1"), effective(true, 2, false));
        assert_eq!(settings.effective("exec-9"), effective(true, 0, false));
        assert_eq!(settings.effective("landing"), effective(true, 0, false));
    }

    /// What `set` writes must read back as the same settings, or a change to one agent would alter another's.
    #[test]
    fn rendered_file_reads_back() {
        let mut settings = Settings::default();
        set(&mut settings, "executors", &["paused=true", "boats=0"]);
        set(
            &mut settings,
            "exec-12",
            &["paused=false", "test_worker=true"],
        );
        set(&mut settings, "exec-3", &["boat_size=large"]);
        set(&mut settings, "landing", &["boats=4", "boat_size=xlarge"]);
        assert_eq!(Settings::parse(Some(&settings.render())).unwrap(), settings);
        let empty = Settings::default();
        assert_eq!(Settings::parse(Some(&empty.render())).unwrap(), empty);
    }

    /// A setting added by a newer tool must not stop agents on older versions, and an older tool must not delete it.
    #[test]
    fn unknown_keys_are_read_past_but_never_rewritten() {
        for text in [
            "[landing]\npaused = true\ncolor = \"red\"\n",
            "[landing]\npaused = true\n\n[executor.exec-1]\ncolor = 1\n",
            "[landing]\npaused = true\n\n[planner]\npaused = true\n",
        ] {
            let mut settings = Settings::parse(Some(text)).unwrap();
            assert!(settings.effective("landing").paused);
            let before = settings.clone();
            let refused = settings
                .set(&Scope::All, &[Assignment::Paused(Some(false))])
                .unwrap_err();
            assert_eq!(refused.code, 1, "{}", refused.message);
            assert_eq!(settings, before);
        }
    }

    /// A known key with an unusable value is an error, not a default: the default is "keep running".
    #[test]
    fn wrong_types_are_errors() {
        for text in [
            "[landing]\npaused = \"yes\"\n",
            "[executors]\nboats = -1\n",
            "[executors]\nboat_size = \"huge\"\n",
            "not toml",
        ] {
            let failure = Settings::parse(Some(text)).unwrap_err();
            assert_eq!(failure.code, 1, "{text}");
            assert!(failure.message.contains("line "), "{}", failure.message);
        }
    }

    /// Mistyped scopes, keys and values are usage errors, found before anything is written.
    #[test]
    fn malformed_arguments_are_usage_errors() {
        for scope in ["", "exec", "exec-", "exec-01", "exec-x", "executor", "All"] {
            assert_eq!(Scope::parse(scope).unwrap_err().code, 2, "{scope:?}");
        }
        for text in [
            "paused",
            "paused=yes",
            "pause=true",
            "boats=-1",
            "boats=33",
            "boats=",
            "boats=xlarge",
            "boat_size=",
            "boat_size=small",
            "boat_size=XLARGE",
            "test_worker=1",
        ] {
            assert_eq!(Assignment::parse(text).unwrap_err().code, 2, "{text:?}");
        }
    }
}
