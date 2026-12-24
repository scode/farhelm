# A read error while a Codex conversation report is applied discards the report for good

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Codex tells Farhelm which conversation it is in, Farhelm opens that conversation's file to check it. If the file
cannot be read at that moment because of a passing system error, Farhelm discards the message instead of trying again.
The session then has no Restart, or, after the user cleared, forked or resumed inside Codex, Restart reopens the earlier
conversation.

## Details

Bucket: `other`. Restart can reopen the conversation the user left, or be missing, but no ordinary route to the failed
read was shown and both conversations survive in Codex. A shown route would make it at least high, since the spec counts
resuming the wrong conversation as lost user work.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-core-9/f2`, `sup-status-2/f5`. Source and contract analysis only, unless the
text says otherwise.

Coverage check when recorded: R-DCCV6 (`CONTRACT/global.md`) accepts losing durable state, "such as a Resume offer", to
local filesystem errors. It does not cover a read refused because the supervisor is out of file descriptors. R-EZETZ
(`CONTRACT/notifications-notices.md`) calls a report "turned away by a passing error" the system working, but its
subject is whether to notify. R-ARERC names only "a store or terminal host that could not be read" as retryable.
FILTER.md's "Harm whose route is not established in shipped code" may fit, since no reviewer found an ordinary route to
a failed read on a healthy host.

`crates/farhelm-supervisor/src/service/core/vendor/codex.rs:216-221` maps every error of locator.verify() to
InvalidRequest. verify (agent_kind/codex.rs:159-186) passes on the io::Error from read_record_header.
service/report_files.rs:285-301 puts a report back only for ErrorKind::Internal or a relaunch in between; any other
refusal is settled and the file deleted. Later turns do not repair it: a Stop is ignored when there is no parsed
previous binding (vendor/codex.rs:173-179) and when the stored binding is ready or names another runtime
(vendor/codex.rs:180-186), as R-EFH4B requires. Only another SessionStart does. Restart's check of the same file
(vendor/codex.rs:25-33) treats the failure as inconclusive.

Route: a Codex SessionStart hook writes the report, the supervisor drains it, and the transcript read fails with an OS
error.

For a `/clear`, the old conversation stays on offer, although R-PBPAY switches identity even when the new transcript is
not saved yet. The user is told nothing: R-X8YP0 gives a launch with an earlier capture no silent-hook warning.

Is it intended? R-ARERC (`service/capture/INTERNALS.md`) defines the retryable refusal as "a store or terminal host that
could not be read" and does not mention agent files. The drain's test
`an_unreadable_file_is_kept_but_an_invalid_one_is_not` (`report_files.rs`) gives the reason for retrying the report file
itself: "a descriptor shortage or a storage hiccup says nothing about the report, which may be the only record of a
conversation switch". That applies equally to the transcript read a moment later. R-816JY requires the retry for the
same read at Restart. R-Q6EV7 (`CONTRACT/sessions-restart.md`) calls a conversation Farhelm never learns of a defect.

Other agents: Grok stores the selection as not resumable and checks again on later events. Antigravity refuses by
explicit rule (R-NEACN, R-4TKCD), and a later Stop can capture the conversation once the record is readable. Codex has
neither the rule nor that recovery. Claude, Muse and custom agents read no transcript. OMP refuses when its own reporter
file cannot be read; how soon a later OMP report repairs that was not traced.

A half-written transcript is not a cause: `lore/2026-11-26-codex-fork-and-vscode-session-sources.md` records that Codex
writes the file before it runs the hook.

Verify: follow the error kind from `open_regular_file` in `agent_kind/records.rs` to `judge_report_file`. No test of a
read error at admission was found; `crates/farhelm/tests/e2e/codex_identity.rs:1398` covers a changed identity.

Fix: map a verify error for which `record_read_is_transient` (`service/core.rs:5970`) holds to `ErrorKind::Internal`, so
the report is retried. A permanently unreadable file would then retry without end, so it needs a bound.

Confidence: confirmed from source that a read error deletes the report; not executed. How likely the read error is was
not established.
