# Stop, Delete or Replace closes a just-opened terminal tab that the question did not count

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A session has one terminal tab. You open a second, start something in it, and press Stop, Delete or Replace before the
session list shows the new tab. The question says one tab will close, but both close, with whatever runs in them. With
Skip session confirmations on, Stop and Replace ask nothing at all.

## Details

Bucket: `highest`. Programs running in a tab the question did not count are ended, and the route is established. The
window is normally well under a second and the question does say that tabs close, so triage may accept it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-session-pane-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover: R-7KJS4 and R-9BG71 (CONTRACT/destructive-consent.md). R-7KJS4's accepted
gap is 'a tab opened after such a prompt was shown'; here the tab was opened before the prompt and was only missing from
the list, and a skipped Stop or Replace shows no prompt at all, so the trigger does not match.

Location: `crates/farhelm-proto/src/lib.rs:3526`.

A tab open is answered before the helm records it, so the drawn row can lag. The precondition sent is yes or no:
DeleteGuard::for_session (crates/farhelm-proto/src/lib.rs:3519-3527) and stop::guard
(crates/gui/farhelm-gui/src/session_list/stop.rs:68-74) ask the host to refuse open tabs only when the row listed none.
With one tab listed no tab condition goes out, and the question counts only the listed tabs
(crates/gui/farhelm-gui/src/session_list/delete.rs:132-146, stop.rs:115-127). The header reaches all three actions from
the drawn row (crates/gui/farhelm-gui/src/session_pane/header.rs:719-748). With no tab listed the host refuses instead.

How to verify: by source. Not executed. How long the list lags: normally one hinted refresh of the host's list, which
the helm starts at once or within 200 ms (R-ZHA8A); 3 seconds more after a refresh that failed (R-611TM); up to the
30-second backstop poll when the hint was held back or lost (R-7P9NS, R-9HWHF; all in
crates/farhelm-helm/src/manager/INTERNALS.md). These are the rules' figures, not measurements.

Fix, if wanted: send the tab ids or count the row listed and let the host refuse any other tab.

Confidence: confirmed by source for the guard and wording; that the answer precedes the list rests on a separate reading
of the helm's tab-open route.

Possible cover: R-7KJS4 summary: 'A terminal tab opened between a prompt that named open tabs and the click is closed
with the others; the prompt need not name the exact tabs (accepted).' Its detail: 'Accepted gap: a tab opened after such
a prompt was shown is closed without its own consent.' R-9BG71: 'A warning that explicitly covers all tabs still covers
them.' Two limits for whoever decides: the detail speaks of a tab opened after the prompt, while here it was opened just
before and was only unlisted; and it gives no reason for accepting it. The skipped Stop and Replace show no prompt, so
R-7KJS4 does not literally cover them.
