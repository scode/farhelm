# The rule for Reset choices leaves out what it does in Restart with

Reviewed commit: de3e6e37b5f536e8241459c145839a2741a4f17a

## TLDR

No user-visible problem was found. In Restart with, the launcher's Reset choices button restores the session's own
settings, as its help says. The written rule says that it returns permissions and the wrapper prefix to the remembered
defaults, which is true only in the launcher's other modes. Someone who follows the rule could "fix" the button wrongly.

## Details

Bucket: `other`. Only the rule's text looks incomplete.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; not reproduced.

Coverage check when recorded: not covered.

- `plans/queue/launcher-environments-explain.md` makes Reset choices wait while an answer is being saved, and keeps
  R-QGM1Z as it is. `plans/queue/folders-stay-with-their-machine.md` also only honors the rule.
- The button's help now names the field as its label does ("conversation ID", "session ID" or "session file"). That
  changed no rule.
- No TODO.md or BUGS.md entry covers it.

Location: `CONTRACT/launch-agent-options.md:104` (R-QGM1Z; its detail, `:498`, holds only the tests)

The rule: "Reset choices returns permissions and the wrapper prefix to their remembered values; a recent setup's saved
choices override them when used, but its historical trust value is ignored."

`LaunchDraft::reset_choices` (`crates/gui/farhelm-gui/src/launcher/draft.rs:1001`) returns early when Restart with was
opened on an agent launch. It restores the launch the launcher opened with (agent, model, effort, permissions, custom
flags and wrapper prefix) and clears the conversation field. The remembered permission is not used. This looks intended:
the method's docs say so, the button's help reads "Restore the session's current settings and clear the conversation
ID." (`launcher/view.rs`; the last words follow the agent's label), and
`restart_with_shows_the_stored_permission_and_resets_to_it` (`launcher/draft_tests.rs:1020`) tests it. It also fits
R-RXD4A (`CONTRACT/sessions-lifecycle.md`), by which Restart with starts from the session's stored settings.

Fix: add the case to R-QGM1Z, for example "In Restart with, it restores the session's stored launch settings and clears
the conversation field", and name that test in `enforced_by`. The docs of `reset_choices` quote the rule beside the
exception, so update the quote. No code change.

Confidence: confirmed from source that the code and the rule's text differ. That the code is what was meant is a
judgment from the three places above; no recorded decision was found.

Possible cover: none found.
