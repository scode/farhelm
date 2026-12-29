# An exit racing a prompt write leaves delivery uncertain even after the host confirms it discarded the prompt

Reviewed commit: 5d8f9419e147966fd1994f6f55130ea92e91b1eb

## TLDR

A user can be told a message might have reached the agent and hesitate to resend even when Farhelm learns it never
arrived.

## Details

Review messages-5/l7 at 5d8f9419e147966fd1994f6f55130ea92e91b1eb

Under crates/farhelm-supervisor/src/direct_agent, runtime.rs:6904–6905 marks the handoff before the socket write. The
host can journal and send exit before accepting the frame, then discard it on a closed pipe
(crates/agent-host/src/host.rs:463–497,710–725,746–783 and a_whole_session_in_process at 1786 onward). The connection
continues delivering events (runtime.rs:6625–6638,6783–6785). Exit at 1611 runs end_driver at 1811–1815, settling the
handed-off prompt as uncertain at 1926–1931 and draining its intent. The later Discarded acknowledgement at 3156–3162
now finds nothing by end position, so neither the retained list nor the warning is corrected. R-ACCKR
(CONTRACT.md:2953–2954) distinguishes a known discard from uncertainty. Keep the pending acknowledgement association
through exit and correct the list, record and viewer warning when a discard becomes known. Compare
runtime/tests.rs:1652–1705 and 1779–1805, which cover exit while outstanding and discard before exit separately.

Suggested bucket: other, conservative but misleading recovery advice in a race, with the prompt still listed.
Confidence: confirmed from source, no execution.

Possible coverage: R-650Q4 keeps uncertainty after runtime close. Here the runtime stays connected after child exit.
messages-10/l6 concerns aggregate counts, a different case.

Revision: Checked the client at crates/farhelm-supervisor/src/hosts/agent_client.rs:629,647–649. Exit is an ordinary
event and the same client delivers the discard. Corrected the event dispatch citation. The assigned commit introduced
the record settlement before draining the intents, with the list added later by #6773.
