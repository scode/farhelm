# New terminal turns grey without saying why, and a slow open shows no progress

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses + for a shell tab on a slow host. The + turns grey and nothing else happens: no tab, no spinner, no
words. Resting the pointer on it still says "Open a new shell tab in this session's folder". Pressing the shortcut again
does nothing. This can last up to 20 seconds. The same unexplained grey + appears while the session is being stopped or
restarted, although the buttons just above it say that the user has to wait for the current action.

## Details

Bucket: `other`. The wait is short on a healthy host and nothing is lost.

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:2076-2098`. The strip computes `refused` from
`session_list::delete::busy` (any request in flight on the session, an opening tab included) or an open menu or dialog,
and passes it to `.disabled(...)`. The hover help is the same fixed text in both cases, and the button never shows as
busy.

`waiting` in `session_list/outcome.rs:309` gives only Restart and Replace a line with a spinner, the host and the
seconds; `TabOpen` returns `None`. So opening a tab is slow work without any sign of progress. A healthy open takes at
least a quarter of a second (`TAB_LAUNCH_SETTLE`, `crates/farhelm-supervisor/src/service/terminals.rs:30`), and the helm
answers after 20 seconds at the latest (`HOST_REPLY_BOUND`, `crates/farhelm-helm/src/sessions.rs:3961`).

`open_from_shortcut` (`set.rs:2740`) returns silently in the same cases. Its comment justifies that with "a disabled
button says why on hover, a chord has nowhere to say it", which is not true of this button.

How to verify: read the places above. `new_terminal_is_refused_while_a_lifecycle_request_is_pending` and
`the_new_terminal_tab_chord_is_refused_where_new_terminal_is` in `terminal/set/tests.rs` pin the refusal and not the
words.

Fix: while a request is pending, use the words the session's other buttons already have, "Wait for the current action on
this session to finish." (`session_list/availability.rs:138`). While a tab is opening, show it, either with a busy + or
with a placeholder tab. The same placeholder would help the separate finding about typing right after the shortcut.

Possible cover: R-DEXZZ and R-M0DN7 say that the button and the shortcut are refused while a request is pending. Neither
says that the refusal may go unexplained. R-N3XXK and R-4WWSV require progress for Restart and Replace and are silent on
tabs. The plan `tab-closes-ask-and-report` changes the same check in its fifth pull request and gives the button a
reason only for a session whose main terminal is lost; it does not cover this wait.

Confidence: confirmed from source, not executed. From the whole-product user-experience review; four reviewers reported
it.
