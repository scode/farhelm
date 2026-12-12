# Escape can interrupt work as the displayed queue drains

Reviewed commit: 453f7e5eeff9b78ed802ad2599ef2cdb984493b8

## TLDR

Escape aimed at retracting a queued prompt can interrupt the agent and stop background commands as the queue drains.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

I kept the higher priority given the potential to stop running commands. The early-input rules may apply but the editor
also specifies which operation Escape should perform.

Reviewer `send/s5`, log line 105, reviewed `453f7e5eeff9b78ed802ad2599ef2cdb984493b8`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1559-1562,1596-1605`

TLDR The window can still show a prompt as queued when Escape changes from taking it back to interrupting work,
including commands left running across turns.

Details: view.rs:3235-3246 draws queued. The first prompt echo while ready clears sending and sets turn_pending
(1088-1102). Mid-turn agents can immediately take another prompt before TurnStarted (1407-1437, deliver 1055-59 flushes
before notifying). Escape binding 3005-07 (components/text_input.rs:1055-1063 checks live text emptiness only) takes no
presented action. On the previous frame showing a second prompt queued, Escape now finds no queue and sends CancelTurn
on sending or turn_pending with no turn yet on screen. Previously no cancel in this gap.

R-HCKBW supervisor CONTRACT.md:631-637 applies to the current turn, R-7SXR6 CONTRACT/harness-antigravity.md:227-231 says
“Cancelling the turn, with Escape or Ctrl+C, also ends those commands.” This can kill a carried dev server. Preserve the
presented drop-vs-cancel choice and refuse a stale drop.

Check a split first echo and Escape before the new state is shown.

Bucket highest, confirmed source path by contract, timing not observed. Caveat: no confirmation dialog (R-CYFE7), this
is the control itself (crates/gui/farhelm-gui/src/prompt/CONTRACT.md:154-158 R-DT3YT).

possible_cover: CONTRACT/helm-connection.md:81-90,310-325,337-341 R-G9KB0 “The accepted gaps R-5NHH8 and R-MJERP allow
early input to act as delivered.” R-5NHH8 “Accepted: confirmed by the maintainer on 2026-10-10.” R-XRNS6 allows early
background updates outside destructive confirmations or retiring launches. GUI direct_agent/INTERNALS.md:123-141 R-DBDAA
expressly permits a later turn as cancel target, but does not say a displayed drop can turn into cancel. proposed_drop
false: no detail expressly justifies switching the chosen action for this harm. Potentially highest, independent
decision needed. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61: confirmed live-state switch. For carried work,
start with a turn holding a command, send A then queue B, deliver through the old turn finish and A echo before its
start (view.rs:1021-1036 takes what is available then yields). A echo lets B go, and Escape before repaint interrupts
instead of removing B.

R-DBDAA GUI direct_agent/INTERNALS.md:16-22,125-130 conditions the key on the local queue. This is a real shipped key
path and no misreading of text is required. Highest retained for possible process loss, distinct from restore/r14
choosing the turn after an intentional interrupt. Contract violation uncertain: CONTRACT/helm-connection.md:83-90
R-5NHH8 allows sub-second input “as delivered” and R-XRNS6 specifically permits keys before background updates except
“destructive confirmations and launches that retire a session”. Neither exception to that allowance applies to Escape.
History spec-lore/HISTORY.md:409-417 confirms this reading.

R-YT23K preserves named guards. Prompt R-DT3YT and R-2TZ5M (prompt/CONTRACT.md:45-51,154-158) favor preserving which
request a control sends. The timing allowance is strong possible_cover, but R-5NHH8 detail :321-325 only dates
maintainer confirmation and R-XRNS6 :337-341 only defines Replace with. Neither says why replacing a drop with a
process-ending interrupt is acceptable. Keep for independent review under the explicit-detail criterion, proposed_drop
false. No destructive confirmation was shown. Additional possible_cover R-ATSYP CONTRACT/direct-agents.md:160-165 “A
prompt sent at once has left the editor's queue, so Esc cannot take it back.” This explains why retraction can fail, not
why a stale retraction should become an interrupt. With R-XRNS6 it strengthens the case for intended live behavior. No
evidence a named confirmation was bypassed. Severity is for possible unintended termination, not the inability to
retract. Preserve for independent judgment. s36 checked vendor/gpui-pre/src/window.rs:6509-6515,6601-6606,6653-6657. A
dirty-frame redraw before key dispatch sets needs_present (:3855), separate from sending the scene to the platform
(:3893-3906). GUI prompt/CONTRACT.md:162-166 R-TS3VJ explicitly recognizes this gap. The redraw alone cannot establish
that the new queue state was visible. No change to possible_cover or priority.
