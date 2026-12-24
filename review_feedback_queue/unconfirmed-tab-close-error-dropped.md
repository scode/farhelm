# When a closed tab's leftover processes cannot be confirmed dead, the error is never shown

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user closes a terminal tab. Its shell ends, but Farhelm cannot confirm that programs it left running were stopped.
Farhelm is supposed to say so. Instead the tab disappears exactly as after a clean close, so the user does not learn
that something may still be running.

## Details

Bucket: `other`. The supervisor retries the cleanup by itself and the trigger is rare, so the established harm is a
missing report. It would move up if leftovers were shown to persist in practice; `R-BV9CM` accepts that the retries end
with a supervisor restart.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-set-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-W9PAV` accepts hiding the tab but requires the close to report what it could not
confirm. `FILTER.md`, "Rare, self-correcting glitches and imprecise diagnostics", does not match: the close failed and
the window shows what a clean close shows.

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:2886`

Supervisor: in close_host_tab, the (Ok(()), Err(survivors)) arm
(crates/farhelm-supervisor/src/service/core/host_tabs.rs, the arm commented 'The host ended but what outlived its hangup
could not be confirmed reaped') calls mark_end_failed(.., true), which sets host_ended; HostTab::finished
(host_tabs.rs:215) is then true, so the tab leaves the listing, hint_sessions_changed is sent, and
tab_close_cleanup_error (crates/farhelm-supervisor/src/service/core.rs:17618) is returned as the reply. Helm:
sessions::close_tab (crates/farhelm-helm/src/sessions.rs:5536) passes the error through http_error. GUI:
Operations::settle stores it as the failure of OpKey::tab (crates/gui/farhelm-gui/src/operations.rs). The only reader of
that key's failure is TerminalSet::render (set.rs:2886-2908), which iterates self.tabs. follow_tabs (set.rs:1551) drops
the tab as soon as the pushed row omits it, so the line is never drawn, or shows only until the push if the reply lands
first. close_tab's completion (set.rs:2856-2872) acts only on Outcome::Done. A grep for OpKey::tab and TabClose finds no
other surface, and Operations::failure's own comment says a key whose subject is gone is drawn by nothing.

Why it is wrong: R-W9PAV (CONTRACT/terminal-tabs.md:199-211) says this close 'reports what it could not confirm' and, in
the same paragraph, that such a tab 'is hidden at once'. R-A2RY0 (CONTRACT/process-cleanup.md:320) requires the
operation to fail visibly, naming tab close in its summary. R-0GZCQ (CONTRACT/global.md:225) requires every failed
operation to surface, and its exceptions do not include this one.

Verify: by source as above. A GUI test would confirm a close of t1, push a row without t1, reply 500 with words, and
look for the words (both orders). Existing tests miss it: a_refused_close_leaves_its_tab_listed_attached_and_live
(tests.rs:3870) and skipped_questions_close_at_once_side_by_side_and_a_refusal_shows_on_its_tab (tests.rs:3927) keep the
refused tab listed.

Fix: in close_tab's completion, or while drawing, surface a refusal whose tab is no longer listed somewhere that
outlives the tab, for example the session's own line or a window notice, taking care not to report the harmless 'no such
tab' answer for a tab that had already gone.

Confidence: confirmed by source, not run.

Possible cover: none known. R-W9PAV accepts hiding the tab but not dropping the report.

Further support: crates/farhelm/tests/e2e/host_tabs.rs,
a_signal_ended_tab_whose_last_sweep_fails_is_hidden_and_does_not_hold_stop, asserts both halves at the supervisor: the
close fails with 'could not be confirmed reaped' and the tab is no longer listed. The doc of the test after it says 'the
reply is the user's only account of what may still run', and that reply is what the window drops. R-0GZCQ's exceptions
were read in full and none covers it. The module docs at set.rs ('A refused close shows under the strip on that tab
alone') describe the design that causes it.
