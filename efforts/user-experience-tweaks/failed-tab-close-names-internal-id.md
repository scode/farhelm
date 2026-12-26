# When a terminal tab cannot be closed, the message names it by an internal ID and does not say what to do

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user closes one of several terminal tabs, or stops the session, and one tab cannot be closed. The message calls it
"terminal tab" followed by a 36-character ID that appears nowhere else in the app, while the tabs are labelled Terminal
1, Terminal 2 and Terminal 3. The user cannot tell which shell may still be running. The message speaks of processes
being "reaped" and of a "terminal host", and it does not say whether Farhelm keeps trying or whether the user has to
close the tab again. After a failed close the red line stays above every terminal of the session, takes up a row, and
cannot be dismissed.

## Details

Bucket: `other`. A close rarely fails, the tab stays listed, and nothing is lost.

Where the words come from: `crates/farhelm-supervisor/src/service/core/host_tabs.rs:1015-1021`, `:1096` and
`:1155-1168`, and `tab_close_cleanup_error` in `service/core.rs:18004`. All of them use the tab's random UUID. For Stop,
`close_tabs_for_stop` (`core.rs:15233`) puts "terminal tab <id>: " in front of an error that already starts with the ID,
so it appears twice. Refused Deletes name it too (`service/session_hosts.rs:1010`), although a comment a few lines below
says that the app "never shows ids". The helm's own timeout for a close names no tab at all
(`crates/farhelm-helm/src/sessions.rs:5517-5545`).

What the app does with them: `TerminalSet::render` (`crates/gui/farhelm-gui/src/terminal/set.rs:2886-2914`) draws one
line per listed tab with a failure, as "Close tab: " plus the host's words. It knows the tab's index there and does not
use its label. With two failures the user sees two lines told apart only by IDs. The line goes when that tab's next
close starts or when the tab goes. The helm passes the words on unchanged.

What the message leaves out: under R-W9PAV Farhelm retries by itself after most failures, but when the first step fails
while the shell still runs, only the user can retry, by closing the tab again. No message says which of the two applies.

How to verify: read the lines above. The end-to-end tests in `crates/farhelm/tests/e2e/host_tabs.rs` (around 1159 and
1263) pin the ID in Stop's notice.

Fix: let the app name the tab, for example "Couldn't close Terminal 2: ...", and send the IDs of the tabs that failed
beside Stop's text so that the app can do the same there. Leave IDs and internal words to the log. Say either that
Farhelm keeps trying or that the user should close the tab again. Let the user dismiss the line. Position-based names
can change under a message; a separate finding asks for stable ones.

Possible cover: R-PHXYW says that Stop's reply names the failed tabs, which an ID the user has never seen does not do.
R-W9PAV requires the close to say what it could not confirm and does not accept these words. R-0GZCQ asks for failures
to surface, and R-6GBV1 calls terminal hosts an implementation detail. The plan `tab-closes-ask-and-report` makes the
line wrap, makes it readable by a screen reader, reports a failure whose tab has already gone
(`unconfirmed-tab-close-error-dropped.md`), and rewords the message for a tab that cannot be read. It does not replace
the ID, add the next step or add a dismiss control.

Confidence: confirmed from source, not executed. From the whole-product user-experience review; eight reviewers reported
it.

After a Stop, the message could end with "Press Stop again to retry." The app shows the host's words unchanged there
(`settle`, `crates/gui/farhelm-gui/src/session_list/stop.rs:333`). Positions shift as other tabs of the same Stop close,
so a host that writes "Terminal 2" can be wrong by the time the user reads it. That is why the host should send the IDs
as data and let the app name the tabs. A test in the app uses "Terminal 2 could not be closed" as its sample, which no
host sends. `cleanup-failures-speak-in-internals.md` is about the reasons themselves.
