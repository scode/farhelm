# Bulk Restart/Replace tells users to resume and retry a Cursor session it can never start

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

Bulk Restart/Replace advises resuming and retrying a Cursor session that it can never start.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `picker/p31`, log line 84, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/gui/farhelm-gui/src/session_list/bulk.rs:1213-1227`

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61, crates/gui/farhelm-gui/src/session_list/bulk.rs:454-463,586-595 captures
NeedsEdit from replace.rs:256-278 for an ended structured Cursor session or command declaring Cursor. Another eligible
marked row enables the batch at bulk.rs:609-616. At :1213-1227 a suspended environment wins before NeedsEdit, sending
:554-555 “Resume it, then try again.” through :185-198 and session_list/outcome.rs:70-74,118-132. Once resumed, that
very same row still gets NeedsEdit, even with confirmations skipped. Replace with is offered on a resumable environment
at session_list/menu.rs:1144-1155 and session_list/environment.rs:194-204 plus hosts/offers.rs:415-424. Before
retirement, b6913e8adcae70703f332af438f55d705cdc6c78^ crates/farhelm-helm/src/sessions.rs:1197-1209,1260-1278 admitted
ordinary recipe launches using create_mode and launches.rs:2257-2281 covers Cursor compilation. A session-owned
environment is distinct from a retired container at session_list/environment.rs:125-145. Preserve the environment
explanation and give Replace with guidance for a resumable environment with NeedsEdit. Avoid the retry instruction
there. Leave deletion precedence intact.

Check the intersection of the Cursor batch cases in session_list/bulk_start_tests.rs:91-155 with the frozen sandbox case
at :463-483. No test run. Further source checks: at b6913e8adcae70703f332af438f55d705cdc6c78^
crates/farhelm-helm/src/provisioning/tensorlake_add.rs:346-359 enters prepare_sandbox_launch and
sessions.rs:2688-2713,2723-2748,2767-2780 passes a normal built-in selection through to compile. The old GUI
session_list/bulk.rs:445-455 allowed copying after resume, and :534-535 supplied the same retry instruction. The change
is the new permanent exclusion that now conflicts with that instruction.

At tip crates/farhelm-helm/src/aggregate.rs:216-239,513-525 publishes the cached info with stale set for disconnected
hosts. GUI session_list/marking.rs:408-415 and bulk.rs:568-570 use the listed ended state without excluding stale rows.
A stable suspended host does not alone make the menu busy (session_list/menu.rs:777-803,988-1002,1097-1129 and
session_list/environment.rs:358-368). launcher/entry.rs:267-288 opens the edited replacement for a resumable environment
when no other launch or modal blocks it.

**tldr** — If a stopped Cursor session is in a suspended environment, a batch with another eligible session tells you to
resume the environment and try again. The same button still cannot start that session after Resume. Replace with can
already prepare a new launch.

**basis** — CONTRACT/session-list.md:517-526 R-QJK5S “A session whose environment is being deleted, suspended, stopped
or changing is left out with a line saying so.” CONTRACT/harness-cursor.md:20-23,44-51 R-HPYP7 “Existing sessions that
selected or declared Cursor cannot use Restart, Restart with, plain Replace” and “Clone and Replace with keep the saved
launch editable and require changing or clearing the Cursor choice.” bulk.rs:554-555 “Resume it, then try again.” cannot
resolve that refusal.

**bucket** — other

**confidence** — confirmed

**caveats** — Source only. Needs an existing ended or missing-terminal Cursor session in a resumable environment and an
eligible second row. Diagnostic issue introduced by making the refusal permanent for this action. No unauthorized send.
The environment explanation itself is correct and required. No claim that every environment permits launch preparation
or that a resume actually occurred.

**possible cover** — R-QJK5S requires the environment explanation but does not require or justify advising a retry that
cannot start the session. Separate from p3, which requires a change after presentation. No proposed drop.

**proposed drop** — false

## Triage note (Grok (old))

The `grok-build` plan (#5306) routed retired Grok (old) sessions and templates through the same retired-agent handling
as Cursor. During triage, check whether this finding applies to Grok (old) as well and widen the outcome if so.
