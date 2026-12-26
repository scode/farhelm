# Many results and refusals appear on screen without a screen reader being told

Reviewed commit: 28ea66844ed25142d86ef08f81b6afeca15c4334

## TLDR

Someone using a screen reader saves a setting, sends feedback, saves a template or searches in New session, and the
result or the refusal appears without a word. They have to go looking for it. Most of these lines stay until the next
attempt, but the "Started “name”" pill is gone after about four seconds.

## Details

Bucket: `other`. The words can be read by a user who goes to them, and nothing is lost. `high` is arguable: failed
actions are common, and `danger-banner-and-alerts-not-announced.md`, the same defect in four other places, is `high`.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; not reproduced.

Coverage check when recorded: partly covered. These places are left out here.

- `plans/queue/screen-readers-hear-changes.md` announces the window's notices, the connection screens, dictation's
  readiness, the danger banner, the refusal beside Launch, the launch progress pill, failed attachments in the upload
  strip and the reason inside a question. It says that "other status and alert elements stay as they are", because no
  outcome names them and "each needs its own look at what repeats". Its "Not built" lines name six of the places below.
- `update-results-not-announced.md`, planned in `plans/queue/app-updates-keep-choices.md`, covers the update status.
- No TODO.md, BUGS.md or `TRIAGE_OUTCOMES.md` entry covers the rest.

Why nothing is said: a status or alert role alone announces nothing. An element's live setting is off unless it or a
parent sets it (`accesskit_consumer` 0.38.0, `node.rs:889`). The Mac adapter announces only an element with a value and
a live setting (`accesskit_macos` 0.26.3, `event.rs:236` and `:298`), the Linux one only an element with a live setting
(`accesskit_atspi_common` 0.19.1, `adapter.rs:72`). The app sets it in two places, `session_pane/trust_band.rs:447` and
`launcher/view/checkout.rs:1037`.

Places checked, none with a live setting. Paths are relative to `crates/gui/farhelm-gui/src/`.

- `settings/choices.rs:669` (`failure_line`), `:690` (`host_failure_line`) and `:755` (`outcome_line`): the failures,
  results and working lines that most Settings pages draw, such as "Importing…" and "ntfy alert settings saved".
- `feedback.rs:544`, `:675` and `:715`: a problem with a field, the thank-you line and a failed send.
- `templates/save_panel.rs:459`: a template that could not be saved.
- `launcher/view.rs:3395`: the launcher's plain warning (plan: not built).
- `launcher/pill.rs:305` and `:362`: "Started “name”" and the pill for resuming or starting a host (plan: not built).
- `launcher/view/search.rs:866`, `:877` and `:1081`: the launcher's command notices and search status.
- `session_list/quick_switcher.rs:1249` and `:1262`: "Loading sessions…", "No sessions match" and a failed read.
- `session_pane/trust_band.rs:388` and `session_pane/hook_band.rs:199`: a refused "Don't show again". The hints
  themselves are announced, through `trust_band::copy`.
- `approvals/region.rs:602` and `approvals/card.rs:146`: an approval answered too late, and a refused answer on a card
  (plan: not built).
- `direct_agent/view.rs:9313`: files refused beside a direct agent's prompt (plan: not built). It has no status role,
  only a plain readable label.

This is not a full list. A text search finds about 120 lines outside the tests that name one of the two roles. I did not
check the others, and some should stay quiet.

What the rules say: R-R6TZG (`CONTRACT/keyboard-focus.md`) asks that status text is exposed, not that it is announced,
and I found no rule that requires it for these places. The code means to announce several of them: the docs of
`problem_line` (`feedback.rs:539`), of `announced` and `alert` in the quick switcher, and a comment in the approval card
(`approvals/card.rs:142`) all say so.

Verify: with VoiceOver or Orca on, make a Settings save fail, or send feedback. In a test, read the live setting from
the accessibility tree, for which the plan's PR 1 adds a helper.

Fix: needs a small decision on which lines speak. The maintainer's answer to "Should an action that fails, is refused or
is dropped always say so where you are looking?" was "Fix them all", which suggests at least the failures. Build on PR 1
of the plan, whose `HostSentence::announced` puts the setting on the words. Setting it on the existing element is not
enough where the words are a plain string (`failure_line`, `problem_line`, both bands), because an alert's name is not a
value. On the late-approval notice it would also read out Dismiss. The three Settings helpers cover many places at once.
Check what repeats: a line that is redrawn, results that change with every typed character, and the same failure twice.

Confidence: confirmed from source that no live setting is set and that both adapters need one. No screen reader was run.

Possible cover: the plan's rule texts, once they land. The new rule says that a refused answer on an approval card is
not announced, and R-EDBS2 will say that a refusal beside a direct agent's prompt "is readable but not announced". They
describe the behavior and do not call it accepted. Announcing those two means changing the rules with it.
