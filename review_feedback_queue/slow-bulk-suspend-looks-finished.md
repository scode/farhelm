# A bulk Suspend or Resume that takes over 20 seconds looks finished, and a later failure isn't reported

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Before leaving for the day a user marks sessions in three sandboxes and presses Suspend. One sandbox takes longer than
20 seconds. The marks and the progress disappear, which is also what success looks like, and the user leaves.

Then that suspension fails. The session goes back to its ordinary state with no message, and the sandbox runs, and costs
money, all night. Nothing in the app says that the suspension was still open when the marks went, or that it failed.

## Details

When a request takes longer than the helm's limit, the helm answers that the work carries on. For Suspend and Resume,
`settle` (`crates/gui/farhelm-gui/src/session_list/bulk_environment/dispatch.rs:104-150`) then removes the lines of all
affected sessions. It reports the host as done (`host_finished`, `crates/gui/farhelm-gui/src/session_list/bulk.rs`,
about line 1247), and `finish_batch` (line 1349) clears the marks. A comment there says that the state pushed later
shows the result. That holds for success. After a failure the sandbox simply shows as running again. For Stop and
suspend, the same function leaves a neutral notice instead.

How to verify: answer a bulk Suspend with the carry-on reply in a test, then push the host back to its running state. No
line, notice or mark is left.

Fix: keep a neutral line such as "Still suspending" on the sessions until the host's state settles, as Stop and suspend
does. If the sandbox then turns out not to be suspended, report the failure on the row or in the notices bell. The
single session's Suspend has the same late failure. It uses separate code and is reported separately, but one report
from the helm would serve both.

Possible cover: R-KS7NC says "Suspend and Resume clear pending work on success or a 504 carry-on reply. Follow host
updates for the latter." R-SQRNA says that the late failure goes to the helm's log. Both state the behavior, and neither
says that an unreported failure is accepted or why.

Suggested bucket: high. A confirmed action fails without a word, at a running cost. Confidence: confirmed from source
for the window. That the late failure reaches only the helm's log is taken from R-SQRNA.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
