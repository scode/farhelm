# Startup queue can be sent to another conversation after Restart with

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

Restart with can send queued prompts and files to a different conversation under changed permissions.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `ready/r15`, log line 41, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1197-1227,1312-1379`

TLDR A prompt and files queued for a starting agent can instead be sent into another conversation after Restart with,
potentially under different permissions.

Details: crates/gui/farhelm-gui/src/direct_agent/view.rs:1459-1467 queues locally. CONTRACT/sessions-lifecycle.md
R-0B625:348-361 allows a named Restart with before capture, and R-XF9CS:306-308 permits changing conversation and
permissions. crates/farhelm-supervisor/src/service/core/direct_agents.rs:201-208,321-341,367-410 admits a connected
runtime with a caught-up host even before ACP setup finishes (direct_agent/runtime.rs:510-512 compares offsets, not
phase), with stop consent if required. :1713-1734 prefers the named conversation, :1749-1769 detaches and closes the
runtime before stopping the agent; :1889-1895 supplies no initial prompt. service/core.rs:14097-14121 sends
DetachCode::Other, which crates/farhelm-helm-client/src/terminal.rs:575-588 retries. No Exited is needed.
terminal/set.rs:1602-1605 retains the same direct surface. view.rs:1197-1227 marks only sending stale and keeps queued.
transcript.rs:496-510 resets run state and view.rs:1008-1023,1312-1379 flushes the previous work on the new attachment
once ready. Tip retains this behavior.

R-A70GF requires waiting prompts dropped when an agent ends, R-DT3YT requires the target and preconditions shown. Bind
unsent work to the originating run, report the change and allow explicit recovery. Distinguish same-run load replay.

Check a named restart before startup ends.

Bucket highest conservatively, confirmed source route for unintended delivery to a different conversation, possible
changed permission mode. Caveat: same host and agent, no assertion of external disclosure or actual actions. No runtime
observation.

possible_cover R-ATSYP says to send once ready but does not explicitly authorize moving work to another conversation.
proposed_drop false. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61:
crates/gui/farhelm-gui/src/launcher/entry.rs:300-324,389-397 accepts a launch with resume capability even before
capture. launcher/view.rs:1524-1533,3160-3163 and launcher/request.rs:804-830 bind consent to stopping and relaunching
with the chosen settings and named conversation. The user did choose that conversation and, if applicable, confirm YOLO.
They did not separately submit old queued instructions to it. This is not a bypass of the YOLO or stop guard
(CONTRACT/destructive-consent.md:67-75 R-MSEN9). launcher/launch.rs:766 says “Restart with never navigates”.
main_view.rs:113,161,307 holds the pane, session_pane.rs:407-416,507-525 keeps the set with the same key and no recovery
card, terminal/set.rs:1602-1605 keeps the same kind. The successful path publishes no intervening exit (supervisor
service/core/direct_agents.rs:1749-1769, service/core.rs:14099-14122). direct_agent/view.rs:1249-1279 preserves queued
work across reattachment, :1190-1204 clears only on live closure, :1044-1059,1369-1378,1416-1438 sends on new readiness.
Distinct from restore r4 involving prompts already on the host. Confirmed source, highest retained for actual
cross-conversation input under possibly different authority, not for changing launch settings themselves. No claim of
the agent subsequently performing any operation. No early-input timing needed.
