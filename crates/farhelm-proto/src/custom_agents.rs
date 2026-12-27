//! A helm-owned catalog entry for an executable the user integrates with Farhelm.
//!
//! The launch identity stays stable when the display name or command changes.
//! Existing sessions keep their compiled command and reporting capability.
//! Changes to the wrapper contract must update the contract changelog in
//! `website/src/content/docs/docs/agents/custom-agent-contract.md`.

use serde::{Deserialize, Serialize, de::value};

use crate::{LaunchHarness, session_launch::is_reserved_placeholder, text::is_presentation_unsafe};

/// The user declares capabilities without Farhelm probing the program on any host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CustomAgent {
    pub id: String,
    pub display_name: String,
    pub command: String,
    pub supports_resumption: bool,
    pub supports_reporting: bool,
}

impl CustomAgent {
    /// Validate a new registration before its command or display name reaches another surface.
    ///
    /// A create also refuses a reserved ID ([`validate_id`]), so no new registration can take a word the CLI selector
    /// would read as a built-in agent type (R-8TTK1, R-7K330). An edit of an existing registration cannot change its ID
    /// and uses [`CustomAgent::validate_saved`].
    pub fn validate(&self) -> Result<(), &'static str> {
        validate_id(&self.id)?;
        self.validate_saved()
    }

    /// Validate a registration already in the catalog, before compiling a launch from it or saving an edit of it:
    /// everything [`CustomAgent::validate`] checks except the reservation.
    ///
    /// A registration saved before a release reserved its ID (`antigravity-acp` became a built-in word) stays in the
    /// catalog and still names one program; only the CLI selector cannot reach it any more (R-7K330). Refusing it here
    /// would stop the launcher from starting, or the user from editing, an agent registered while its ID was valid,
    /// which the reservation was never meant to do.
    pub fn validate_saved(&self) -> Result<(), &'static str> {
        validate_id_shape(&self.id)?;
        if self.display_name.trim().is_empty()
            || self.display_name.chars().any(is_presentation_unsafe)
        {
            return Err("enter a display name without control or invisible formatting characters");
        }
        validate_command(&self.command)
    }
}

/// A custom agent ID a new registration or the CLI selector may use: [`validate_id_shape`] plus no built-in agent
/// type's word and no reserved word (R-8TTK1, R-7K330).
///
/// The reservation keeps `--agent <word>` unambiguous, so it belongs to the places that create a registration or read
/// the user's word. It is not a property of a stored launch, where the harness (`Custom`) and the ID travel in separate
/// fields: every new built-in agent type reserves its word, and a session, template or registration saved while that
/// word was a valid ID must keep loading. Those use [`validate_id_shape`].
pub fn validate_id(id: &str) -> Result<(), &'static str> {
    validate_id_shape(id)?;
    if matches!(
        id,
        "command" | "custom" | "default" | "generic" | "none" | "shell"
    ) || LaunchHarness::deserialize(value::StrDeserializer::<value::Error>::new(id)).is_ok()
    {
        return Err("this ID is reserved by Farhelm");
    }
    Ok(())
}

/// Whether `id` has a custom agent ID's shape, usable unchanged as a URL segment: at most 32 lowercase letters or
/// digits, with hyphens only inside. It ignores the reservation ([`validate_id`]), because stored launches, templates
/// and registrations must outlive a release that turns their ID into a built-in word.
pub fn validate_id_shape(id: &str) -> Result<(), &'static str> {
    let alnum = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    if id.len() > 32
        || !id.bytes().next().is_some_and(alnum)
        || !id.bytes().last().is_some_and(alnum)
        || !id.bytes().all(|b| alnum(b) || b == b'-')
    {
        return Err("use up to 32 lowercase letters or digits, with hyphens only within the ID");
    }
    Ok(())
}

/// A catalog command names one program. Wrapper prefixes and full command lines have their own parsing paths.
fn validate_command(command: &str) -> Result<(), &'static str> {
    if command.contains(char::is_whitespace) {
        return Err(
            "Enter one program without spaces or other whitespace. To pass arguments, use a wrapper script.",
        );
    }
    let executable_name = !command.contains('/') && !command.starts_with('~');
    if command.is_empty()
        || command.starts_with('-')
        || command.ends_with('/')
        || !(executable_name || command.starts_with('/') || command.starts_with("~/"))
        || command.chars().any(is_presentation_unsafe)
        || is_reserved_placeholder(command)
    {
        return Err("use a program name on PATH, an absolute path, or a path beginning with ~/");
    }
    Ok(())
}

/// Model and effort are literal arguments in the wrapper contract.
pub fn validate_model_or_effort(value: &str) -> Result<(), &'static str> {
    if value.is_empty()
        || value.len() > 256
        || !value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-'))
    {
        return Err("use 1 to 256 lowercase letters, digits, hyphens, or underscores");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONTRACT: &str =
        "website/src/content/docs/docs/agents/custom-agent-contract.md, Contract changelog";

    /// A catalog ID can be used unchanged in a URL or CLI flag after a rename of its display name.
    #[farhelm_testtrace::test]
    fn custom_ids_exclude_existing_cli_choices() {
        for id in ["acme-code", "1", &"z".repeat(32)] {
            assert!(validate_id(id).is_ok(), "{id}: {CONTRACT}");
        }
        for id in [
            "",
            "ACME",
            "acme_code",
            "-acme",
            "acme-",
            "a/b",
            "codex",
            "bash",
            "custom",
            "default",
            &"z".repeat(33),
        ] {
            assert!(validate_id(id).is_err(), "{id}: {CONTRACT}");
        }
    }

    /// Why: every new built-in agent type reserves its word, and a user may already have a registration, sessions and
    /// templates under it. The reservation must keep the CLI selector unambiguous without making that saved state
    /// unloadable, as it once threatened to for `antigravity-acp`.
    ///
    /// Specified: a built-in or reserved word fails [`validate_id`] and a create ([`CustomAgent::validate`]),
    /// but passes [`validate_id_shape`] and [`CustomAgent::validate_saved`]; a malformed ID fails all four.
    #[farhelm_testtrace::test]
    fn a_reserved_id_is_refused_for_writes_but_keeps_its_shape() {
        let agent = |id: &str| CustomAgent {
            id: id.into(),
            display_name: "Acme".into(),
            command: "acme-code".into(),
            supports_resumption: true,
            supports_reporting: false,
        };
        for id in ["antigravity-acp", "grok", "grok-build", "codex", "custom"] {
            assert!(validate_id(id).is_err(), "{id}");
            assert!(agent(id).validate().is_err(), "{id}");
            assert_eq!(validate_id_shape(id), Ok(()), "{id}");
            assert_eq!(agent(id).validate_saved(), Ok(()), "{id}");
        }
        for id in ["Acme", "-acme", ""] {
            assert!(validate_id_shape(id).is_err(), "{id}");
            assert!(agent(id).validate_saved().is_err(), "{id}");
        }
    }

    /// An absolute path can still fail because of a pasted space or arguments. Explain that restriction even
    /// when the path itself would be valid, and keep refusing whitespace at either end.
    #[farhelm_testtrace::test]
    fn catalog_commands_name_one_executable() {
        for path in ["acme-code", "/opt/acme/bin/agent", "~/bin/acme-code"] {
            assert!(validate_command(path).is_ok(), "{path}: {CONTRACT}");
        }
        for path in [
            "",
            "-help",
            "./agent",
            "bin/agent",
            "~other/bin/agent",
            "~/",
            "{conversation}",
            "{farhelm_args}",
            "a\0b",
        ] {
            assert!(validate_command(path).is_err(), "{path}: {CONTRACT}");
        }
        for path in [
            "acme code",
            "/opt/acme/agent --profile work",
            "/opt/Acme Tools/agent",
            " acme",
            "~/bin/acme ",
            "acme\t",
        ] {
            assert_eq!(
                validate_command(path),
                Err(
                    "Enter one program without spaces or other whitespace. To pass arguments, use a wrapper script."
                ),
                "{path:?}: {CONTRACT}"
            );
        }
    }

    /// Why: a launch checks its registration again, so a check that grew to every character the app spells out would
    /// stop an agent that was registered with a selector in its display name or path and works today (R-99X1Y).
    ///
    /// Specified: a registration whose display name and command each hold a selector outside an emoji passes the create
    /// check and the saved one; a zero-width space in either still fails both.
    #[farhelm_testtrace::test]
    fn a_selector_outside_an_emoji_is_no_reason_to_refuse_an_agent() {
        let agent = |display_name: &str, command: &str| CustomAgent {
            id: "acme-code".into(),
            display_name: display_name.into(),
            command: command.into(),
            supports_resumption: true,
            supports_reporting: false,
        };
        let shown_escaped = agent("Acme\u{fe0f}", "/opt/acme\u{fe0f}/agent");
        assert!(crate::text::needs_spelling_out(&shown_escaped.display_name));
        assert_eq!(shown_escaped.validate(), Ok(()));
        assert_eq!(shown_escaped.validate_saved(), Ok(()));
        for refused in [
            agent("Ac\u{200b}me", "acme-code"),
            agent("Acme", "acme\u{200b}-code"),
        ] {
            assert!(refused.validate().is_err(), "{refused:?}");
            assert!(refused.validate_saved().is_err(), "{refused:?}");
        }
    }

    /// Custom values need no catalog entry, but the wrapper receives only values within the documented grammar.
    #[farhelm_testtrace::test]
    fn custom_model_and_effort_are_bounded_literals() {
        for valid in ["fast-v2", "deep_reasoning", &"a".repeat(256)] {
            assert!(
                validate_model_or_effort(valid).is_ok(),
                "{valid}: {CONTRACT}"
            );
        }
        for invalid in [
            "",
            "FAST",
            "fast effort",
            "effort.medium",
            "é",
            &"a".repeat(257),
        ] {
            assert!(
                validate_model_or_effort(invalid).is_err(),
                "{invalid}: {CONTRACT}"
            );
        }
    }
}
