# Down then Enter can discard queued work when the agent removes the next menu row

Reviewed commit: 21123d0a545e5c3502fb3924dd0631ef3d02af7c

## TLDR

If the agent removes a menu row, Down then Enter can clear the queue instead of selecting that row.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `queue/q10`, log line 48, reviewed `21123d0a545e5c3502fb3924dd0631ef3d02af7c`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1749-1754,1861-1888,1446-1479`

21123d0a545e5c3502fb3924dd0631ef3d02af7c source only. TLDR Down then Enter can discard queued work when the agent
removes the next menu row. The screen shows /cl with the built-in highlighted and an agent command below. The agent
withdraws its command just before Down. The handler walks the live list, now one row, so Down wraps onto the destructive
built-in (slash.rs:248-271,375-385). Enter accepts it as selected, bypassing the fallback guard and draining queued work
(view.rs:1987-2018). The user can press both before a new frame is shown: vendor/gpui-pre/src/window.rs:6509-6515 draws
dirty state at key dispatch without presenting. This is a changed consequence of existing navigation. Bind keyboard
navigation to presented row identities and refuse if the chosen row disappeared; check a metadata withdrawal between
showing the list and fast Down/Enter. GUI prompt/CONTRACT.md:154-166 R-DT3YT/R-TS3VJ require the row shown. An actual
deletion of submitted prompts can occur, though unlike involuntary dismissal the built-in was initially highlighted.

Bucket highest.

Confidence confirmed by source.

possible_cover CONTRACT/helm-connection.md:81-95,314-341 R-5NHH8 “Accepted: confirmed by the maintainer on 2026-10-10.”
and R-XRNS6 permit early input in general. Neither detail says why this destructive command switch is acceptable.
R-P2EH0:350-353 addresses scrolling an explicit choice out of view, not a changed list.

Bucket uncertain because the built-in was initially highlighted; deletion is real and not based on misreading a stale
display. proposed_drop false. Stronger route at f677bd92fbe8e8a2e05117c293808c31e9ce5f61 supersedes the initially
highlighted built-in caveat. For /cl the presented list includes the built-in then two distinct matching agent rows. The
first agent row is highlighted. An available_commands_update removes only the second agent row (supervisor
direct_agent/acp.rs:2054-2062,2753-2767). GUI direct_agent/view.rs:1893-1920 retains the first via identity, but
:1781-1787 uses the new length and slash.rs:375-385 wraps Down to the built-in. Enter at :1465-1499 sees Some, skipping
the stale guard. :2019-2049 drains the pending queue. The built-in was never shown highlighted on this path. GPUI
window.rs:3893-3906,6509-6515 separates presentation from key dispatch.

R-P2EH0 addresses off-screen layout of a user's explicit choice, not this change of destination. R-5NHH8/R-XRNS6 remain
possible_cover for early keys, with no detail explaining acceptance of this destructive change. Keep highest given
actual submitted queue loss and distinguish from replacing the default without navigation. proposed_drop false.
