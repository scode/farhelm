# After 20 seconds a Stop, Restart or Rename shows a red "still being carried out" line that never settles

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user stops, restarts or renames a session on a slow or poorly connected host. After 20 seconds the session shows a red
line: "Stop: the host did not answer within 20 seconds; the request is still being carried out, and the session list
will show its result".

If the action then succeeds, the red line stays beside the correct status, for hours if the user does nothing else with
that session. It has no close button. If the action then fails, the line also stays, and the reason is written only to
Farhelm's log. After a silent network drop the request may never have reached the host at all, so the user can walk away
believing an agent is being stopped while it keeps working.

## Details

Bucket: `high`. Slow hosts and dropped links are ordinary for remote sessions, the failure is silent, and the text on
screen is false from then on. It is below `highest` because nothing is lost and the session's status in the list is
right once the host answers again.

The helm: `within_host_reply_bound` (`crates/farhelm-helm/src/sessions.rs:3969`) writes the promise. `await_host_reply`
(`sessions.rs:4021`) answers 504 at `HOST_REPLY_BOUND` and hands the work to `log_late_failure` (`sessions.rs:4059`),
which only logs a warning. Rename, Stop, Restart, Replace and ordinary Delete all answer this way; Delete has its own
sentence (`sessions.rs:4265`). `retain_late_checkout_notice` (`sessions.rs:4299`) keeps only the notice of a late
success.

The window: a 504 counts as a refusal like any other (`crates/gui/farhelm-gui/src/operations.rs:651`) and is stored in
the danger ink. The module documentation of `crates/gui/farhelm-gui/src/session_list/outcome.rs:13` states that the line
lasts until the session's next operation starts. Only the notices of Stop and suspend are cleared by pushed host state.
In the Rename dialog the same sentence shows under the field, and stays there after the rename lands.

The claim that the request is being carried out is also not something the helm knows. A dead SSH link is noticed only
after three missed keepalives of 15 seconds each (`crates/farhelm-helm/src/ssh.rs:131`), which is later than the
20-second reply, so on a link that died silently this sentence is what normally appears first.

What is already planned: `plans/queue/deletes-finish-or-say-why.md` puts a late failure of a Delete or Replace in the
notices bell (`late-delete-replace-failure-only-logged.md`). It says it does not build a change to the session's stale
line, nor a notice for Stop, Restart or Rename. `late-stop-drops-unclosed-tab-notice.md` covers the notice about tabs
that a late, successful Stop could not close. This file is about what remains: the late failures of Stop, Restart and
Rename, and the line that stays for all five actions.

Rules: R-JEEEJ (`crates/farhelm-helm/src/sessions/CONTRACT.md`) specifies the 20-second reply and says nothing about
what follows it. R-97RYH (`CONTRACT/helm-connection.md`) says an action the user started "is never lost silently: it
completes and reports its outcome", and R-0GZCQ (`CONTRACT/global.md`) asks for an error for every failed operation.

Fix: give the helm's own deadline reply a marker, as Stop and suspend has, and draw it as a neutral pending line. Word
it so that it does not claim more than is known, for example "The host has not answered yet. Check the session once it
responds." Clear it when the pushed session shows the result, and replace it with the late failure when one arrives, by
the route the plan above adds for Delete and Replace.

Verify: in a GUI test, settle a Stop with the 504 body, push the session as exited, and check that the line is gone. In
a helm test, fail a Stop after the bound and check that the failure is published.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.

Pressing Restart again is the obvious way to clear the line, and it stops the agent that has just started.

`Operations::settle` (`crates/gui/farhelm-gui/src/operations.rs:1116-1161`) stores every reply other than a success as a
failure, and `admit` (1098-1111) clears it only when the next operation starts. `CARRIES_ON` in
`crates/gui/farhelm-gui/src/session_list/environment.rs:108-113` is the precedent for a neutral line that ends with the
work. The outcome that clears the line is a new run after a Restart, an ended agent after a Stop and the new title after
a Rename. R-FYHV7 says that a failure or partial result shows on the session's row, and not that a timeout outlives the
success that followed.
