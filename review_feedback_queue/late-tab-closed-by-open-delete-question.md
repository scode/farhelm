# A Delete that named open tabs also closes a tab that finishes opening behind the question

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You press New terminal on a slow host, the request is reported as failed, and you delete the session. If the shell opens
anyway while the Delete question is up, it is closed without having been named.

## Details

Bucket: `other`. By the only route found, the user cannot have typed into the late tab, so what ends is a new shell and
whatever its startup files began.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-session-pane-4/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover, judged insufficient. (CONTRACT/destructive-consent.md, R-7KJS4)

Location: `crates/gui/farhelm-gui/src/session_list/delete.rs:376`.

command() sends DeleteGuard::Unconditional with no flag (crates/gui/farhelm-gui/src/session_list/delete.rs:368-377);
crates/gui/farhelm-gui/src/session_pane/tests.rs:1109-1113 pins it. In the window a New terminal request normally cannot
complete behind a Delete question: it runs on the session's own operation key
(crates/gui/farhelm-gui/src/terminal/set.rs open_tab, OpKey::session), a busy key refuses the Delete
(crates/gui/farhelm-gui/src/session_list/delete.rs send_delete, 'A session that already has a request in flight sends
nothing') and its control (busy()), and the New terminal button is disabled while the question holds the keyboard
(crates/gui/farhelm-gui/src/terminal/set.rs:2072-2073, delete::busy || layers::focus_layer_open). The one route left is
a request the helm answered 500 or 504, which frees the key while the supervisor may still create the tab; open_tab
records that case as pointer_open_unresolved. No command-line or agent path that opens a tab was found: outside tests
and the GUI, OpenTab is sent only by the helm's route. While the question is up the user cannot type into the late tab,
so what is lost is a new shell and whatever its startup files began.

Confidence: confirmed by source for the GUI and helm sides: the helm's open_tab
(crates/farhelm-helm/src/sessions.rs:5502) answers at its reply bound with 'the request to open the tab is still being
carried out' and moves the request to a server task, so the tab can open afterwards. Not executed.

Possible cover: accepted by R-7KJS4 (CONTRACT/destructive-consent.md): 'Accepted gap: a tab opened after such a prompt
was shown is closed without its own consent.' The detail section gives no reason; spec-lore/HISTORY.md (2026-10-01)
records the maintainer accepting 'a tab opened before the click ... as closed with the others'.

Added when recorded: this was first proposed as covered by R-7KJS4. An independent check found that the rule says
"Accepted gap" but gives no reason, so triage may only need to add one. It also noted that the claim above of a single
route considered one app's own operation lock, not a second desktop app on the same helm that opens a tab.
