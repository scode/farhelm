//! Literal conversation selectors cross the same argument boundary whether they come from a launch request or a
//! captured report. The desktop uses these checks to show the helm's validation beside the field before submission.

use crate::{LaunchHarness, session_launch::is_reserved_placeholder};

/// Maximum byte length of a bare conversation ID. Session files have their own limit ([`MAX_SESSION_PATH_BYTES`]), and
/// encoded locators theirs in the supervisor.
pub const MAX_CONVERSATION_ID_LEN: usize = 128;

/// Maximum byte length of a session file's path, whether a user names the file for a start or an agent reports it.
///
/// One limit for both, so that a user can enter every length of path Farhelm itself captures and resumes. It also bounds
/// what a captured path may take in the supervisor's store (R-G6Q9K).
pub const MAX_SESSION_PATH_BYTES: usize = 4 * 1024;

/// Prefix on stored Pi locators.
pub const PI_LOCATOR_PREFIX: &str = "pi:";
/// Prefix on stored OMP locators.
pub const OMP_LOCATOR_PREFIX: &str = "omp:";
/// Prefix on stored Codex locators.
pub const CODEX_LOCATOR_PREFIX: &str = "codex:";
/// Prefix on stored Grok locators.
pub const GROK_LOCATOR_PREFIX: &str = "grok:";
/// Prefix on stored Claude locators: the reported session id together with the transcript file Claude named, which
/// Restart checks for before resuming.
pub const CLAUDE_LOCATOR_PREFIX: &str = "claude:";

/// Encoded locators cannot be reused as literal IDs in a custom agent's resume arguments.
///
/// Keep the contract changelog in `website/src/content/docs/docs/agents/custom-agent-contract.md`
/// up to date when this vocabulary changes.
pub const RESERVED_LOCATOR_PREFIXES: [&str; 5] = [
    PI_LOCATOR_PREFIX,
    OMP_LOCATOR_PREFIX,
    CODEX_LOCATOR_PREFIX,
    GROK_LOCATOR_PREFIX,
    CLAUDE_LOCATOR_PREFIX,
];

/// Whether a token claims Farhelm's encoded locator format. Even a malformed locator keeps its prefix reserved.
pub fn is_reserved_locator_token(value: &str) -> bool {
    RESERVED_LOCATOR_PREFIXES
        .into_iter()
        .any(|prefix| value.starts_with(prefix))
}

/// Whether a bare id can occupy one literal resume argument. A leading dash would introduce an option. A Farhelm
/// placeholder would be read again by a later substitution pass. The check permits new vendor id formats within
/// these bounds without attempting to verify a conversation exists.
pub fn is_plausible_conversation_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_CONVERSATION_ID_LEN
        && !id.starts_with('-')
        && !is_reserved_placeholder(id)
        && has_only_literal_characters(id)
}

/// Whether `value` holds only the characters a selector may have: printable ASCII without spaces, quotes or backslashes.
fn has_only_literal_characters(value: &str) -> bool {
    value
        .chars()
        .all(|c| c.is_ascii_graphic() && c != '"' && c != '\'' && c != '\\')
}

/// Refuse a selector that is not one literal argument of at most `limit` bytes, with a message that names the rule it
/// broke (R-Q5V18). `noun` names the value in that message.
///
/// The length comes last: by then the value is ASCII, so the count in the message is one of characters as well as bytes,
/// and a value that breaks another rule is never reported as merely too long.
fn check_selector(noun: &str, value: &str, limit: usize) -> Result<(), String> {
    if value.is_empty() {
        return Err(format!("{noun} must not be empty"));
    }
    if value.starts_with('-') {
        return Err(format!("{noun} must not start with a dash"));
    }
    if is_reserved_placeholder(value) {
        return Err(format!("{noun} must not be a Farhelm placeholder"));
    }
    if let Some(prefix) = RESERVED_LOCATOR_PREFIXES
        .into_iter()
        .find(|prefix| value.starts_with(prefix))
    {
        return Err(format!(
            "{noun} must not start with '{prefix}' (reserved by Farhelm)"
        ));
    }
    if !has_only_literal_characters(value) {
        return Err(format!(
            "{noun} may contain only printable ASCII characters, without spaces, quotes or backslashes"
        ));
    }
    if value.len() > limit {
        return Err(format!(
            "{noun} is {} characters long, and the limit is {limit}",
            value.len()
        ));
    }
    Ok(())
}

/// Validate a bare conversation ID, including what a custom agent reports for its session.
/// Use [`validate_launch_conversation`] for a named start so refusals match the agent's field.
///
/// Its grammar and its 128-byte limit are part of the public custom-agent contract, so they do not follow the longer
/// limit of session files.
pub fn validate_named_conversation(value: &str) -> Result<(), String> {
    check_selector("conversation ID", value, MAX_CONVERSATION_ID_LEN)
}

/// A peer-supplied ID behind a fixed Copy label needs a narrower alphabet
/// than an argument Farhelm quotes itself. The user may paste it into a shell.
pub fn copyable_conversation_id(id: &str) -> bool {
    validate_named_conversation(id).is_ok()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

/// Check a selector where the agent is not known, with the larger limit of the two.
///
/// It keeps a value from reading as an option or a placeholder, but lets an ID over its own limit pass. Whoever knows the
/// agent applies the exact rule with [`validate_launch_conversation`].
pub fn validate_selector_for_any_agent(value: &str) -> Result<(), String> {
    check_selector(
        "conversation ID or session file path",
        value,
        MAX_SESSION_PATH_BYTES,
    )
}

/// Check the one-time selector of a named start by its harness's rules, before it goes into argv.
///
/// An ID has the short limit. A session file has a path's, and goes to the harness as a literal path, absolute or relative
/// to the session folder, so a leading tilde cannot designate the user's home. Encoded locators belong to Farhelm's
/// captured restart flow and are refused for both.
pub fn validate_launch_conversation(harness: LaunchHarness, value: &str) -> Result<(), String> {
    let name = harness.conversation_field_name();
    if !harness.named_conversation_is_file() {
        return check_selector(name, value, MAX_CONVERSATION_ID_LEN);
    }
    let path = format!("{name} path");
    check_selector(&path, value, MAX_SESSION_PATH_BYTES)?;
    if value.starts_with('~') {
        return Err(format!(
            "{path}s do not expand ~; use an absolute or relative path"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The public reporter and named launch pass IDs through the same literal argument boundary.
    /// Encoded locator prefixes stay reserved even when the rest of the locator is malformed.
    #[farhelm_testtrace::test]
    fn named_conversation_ids_keep_the_custom_agent_contract() {
        const CONTRACT: &str =
            "website/src/content/docs/docs/agents/custom-agent-contract.md, Contract changelog";
        for id in ["conv-123", "repo/path:123", &"a".repeat(128)] {
            assert!(validate_named_conversation(id).is_ok(), "{id}: {CONTRACT}");
        }
        for id in [
            "",
            "-arg",
            "a b",
            "a\nb",
            "a'b",
            "a\"b",
            "a\\b",
            "é",
            "{conversation}",
            &"a".repeat(129),
        ] {
            assert!(
                validate_named_conversation(id).is_err(),
                "{id:?}: {CONTRACT}"
            );
        }
        for prefix in RESERVED_LOCATOR_PREFIXES {
            assert!(
                validate_named_conversation(prefix).is_err(),
                "{prefix}: {CONTRACT}"
            );
        }
    }

    /// Specified (R-Q5V18): Pi and OMP take a session file path of up to 4096 bytes, every other agent an ID of up to 128.
    /// One byte more is refused with the limit that applies. The check for a value whose agent is unknown allows the larger
    /// limit.
    ///
    /// Why: a session file's full path is easily longer than an ID, and used to be refused by the ID's limit without a word
    /// about its length.
    #[farhelm_testtrace::test]
    fn session_files_have_a_path_sized_limit_and_ids_keep_theirs() {
        let path = |bytes: usize| format!("/{}", "p".repeat(bytes - 1));
        for (harness, limit) in [
            (LaunchHarness::Pi, 4096),
            (LaunchHarness::Omp, 4096),
            (LaunchHarness::Claude, 128),
            (LaunchHarness::AntigravityAcp, 128),
            (LaunchHarness::OpenCode, 128),
            (LaunchHarness::Custom, 128),
        ] {
            assert_eq!(
                validate_launch_conversation(harness, &path(limit)),
                Ok(()),
                "{harness:?}"
            );
            let reason = validate_launch_conversation(harness, &path(limit + 1)).unwrap_err();
            assert!(
                reason.ends_with(&format!(
                    "is {} characters long, and the limit is {limit}",
                    limit + 1
                )),
                "{harness:?}: {reason}"
            );
        }
        assert_eq!(validate_selector_for_any_agent(&path(4096)), Ok(()));
        assert!(validate_selector_for_any_agent(&path(4097)).is_err());
    }

    /// A refusal must point to the field the launcher shows (R-Q5V18). The public reporter and the relay
    /// before agent selection have no such field, so neither should pick up a particular agent's wording.
    #[farhelm_testtrace::test]
    fn a_refused_selector_names_the_agents_field() {
        for &harness in LaunchHarness::ALL {
            let name = harness.conversation_field_name();
            let reason = validate_launch_conversation(harness, "-x").unwrap_err();
            assert!(reason.starts_with(name), "{harness:?}: {reason}");
        }
        for harness in [LaunchHarness::Pi, LaunchHarness::Omp] {
            let reason = validate_launch_conversation(harness, "~/file").unwrap_err();
            assert!(
                reason.starts_with("session file paths"),
                "{harness:?}: {reason}"
            );
        }
        assert_eq!(
            validate_named_conversation("-x").unwrap_err(),
            "conversation ID must not start with a dash"
        );
        assert_eq!(
            validate_selector_for_any_agent("-x").unwrap_err(),
            "conversation ID or session file path must not start with a dash"
        );
    }

    /// Specified (R-Q5V18): a refusal names the rule the value broke, for an ID, a session file and a value of an unknown
    /// agent alike. A character outside ASCII gets a message that says ASCII; an empty value, a leading dash, a placeholder
    /// and a reserved prefix each get their own, also when the value is too long as well.
    ///
    /// Why: one message used to list some of the rules for every refusal, and none of those listed was the one a path with
    /// an accent or a long path had broken.
    #[farhelm_testtrace::test]
    fn a_refused_selector_is_told_which_rule_it_broke() {
        let long = "x".repeat(MAX_SESSION_PATH_BYTES);
        let cases = [
            (String::new(), "must not be empty"),
            ("-resume".into(), "must not start with a dash"),
            (format!("-{long}"), "must not start with a dash"),
            ("{conversation}".into(), "must not be a Farhelm placeholder"),
            (
                "pi:x".into(),
                "must not start with 'pi:' (reserved by Farhelm)",
            ),
            (
                format!("claude:{long}"),
                "must not start with 'claude:' (reserved by Farhelm)",
            ),
            ("/home/é".into(), "only printable ASCII characters"),
            ("a b".into(), "without spaces, quotes or backslashes"),
            (long + "x", "characters long, and the limit is"),
        ];
        for (value, expected) in cases {
            for refusal in [
                validate_named_conversation(&value),
                validate_selector_for_any_agent(&value),
                validate_launch_conversation(LaunchHarness::Pi, &value),
            ] {
                let reason = refusal.unwrap_err();
                assert!(reason.contains(expected), "{expected}: {reason}");
            }
        }
    }
}
