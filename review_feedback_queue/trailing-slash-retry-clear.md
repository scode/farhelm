# Retrying a restored agent command can discard the queue

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Retrying a restored agent command named /clear can start over and discard unrelated prompts.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### Retrying a restored agent command can discard the queue

Reviewer `slash/l11`, log line 57, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:2581-2587`

TLDR: If the agent’s own clear command returns to the editor after a disconnect, pressing Enter to retry it requests a
fresh conversation and discards waiting prompts instead.

Details: An agent row sharing the name clear sends an ordinary prompt (slash.rs:444, view.rs:1233-1242). A dropped send
missing from the next snapshot comes back as plain /clear via view.rs:2581-2587 and slash.rs:548-557. History does the
same at view.rs:1570-1581. Neither reopens the menu. Enter therefore takes slash.rs:484-492 and executes the built-in.
Tip view.rs:1154-1179,2976-2985,1465-1499,2019-2053 still does this: before_clear is false for the agent's command, no
hidden pick is retained, and queued prompts can be discarded even during a turn. For example the ordinary prompt can be
retried after more work has queued, or recalled with history.

R-A70GF direct_agent/CONTRACT.md:101-104 promises the user can decide whether to send it again. Preserve prompt
provenance on recovery or require fresh selection when ambiguous.

Check restored/recalled commands separately from manually typed /clear.

Bucket: highest.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: R-P8XKC direct_agent/CONTRACT.md:177-182 specifies a closed-menu “one-line draft ... exactly `/clear`”
runs the built-in.

R-51AQN direct_agent/INTERNALS.md:293-296 explicitly keeps restored prompts closed but neither explains accepting
destructive reinterpretation of a failed prompt. No drop. proposed_drop: false. Basis: cited source and contract above.
Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61: Same root and consequence as queue q11. Count once. A shipped
menu click on the agent-provided row (not hand-typed closed-menu text) uses slash.rs:444,824-827 and
view.rs:1941-1952,1539-1551. After a send that was not followed by a clear, :1154-1179,2976-2985 restores the plain word
when missing on reconnect. Even without a disconnect, a delivered prompt in transcript.rs:379-387,673-679 is reachable
by history Up at view.rs:1802-1805,1814-1855, which closes the menu. Both routes bypass :1476-1492.

R-51AQN direct_agent/INTERNALS.md:293-299,307-311 specifically allows duplicate names and limits its refusal to retained
picks. This is destructive reinterpretation across history or put-back, distinct from q6 (pane inert), q7 (row returns),
q10 (arrow) and q15 (whitespace completion). Input premise is ACP-advertised clear, not a claim about one vendor. A live
ready session can have locally queued work or supervisor-held prompts even if busy (view.rs:2006-2049,
crates/farhelm-supervisor/src/direct_agent/acp.rs:1254-1278). Retain highest. No coverage drop. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: Queue q6 is a separate mechanism from q11/l11. session_pane.rs:564-581,
terminal/set.rs:917-922,1426-1431 propagate host unavailability. direct_agent/view.rs:827-846,2970-2976,3680-3693 omit
the editor anchor but keep the draft. layers.rs:583-592,1130-1131 closes on missing anchor and slash.rs:640-650 treats
that as dismissal. After recovery, the user must refocus and submit once live and ready (:2006-2019), with work still
waiting despite the :840 flush (e.g. a continuing turn on a non-mid-turn agent, :1369-1377).

R-51AQN :289-291 explicitly closes the menu on inert, while :307-311 ends the refusal on user choice/edit/dismissal.
Neither states why automatic anchor loss counts as user dismissal. Unlike l11, q6 requires no history or put-back. No
separate q6 copy filed here. No change to l11 bucket or disposition. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: Concrete queued-work premise even on a mid-turn-capable agent: after a
delivered agent command, a pending permission request blocks new sends (view.rs:1369-1377,1407-1412,1549-1551, and
direct_agent/tests.rs:611-652). With another prompt now queued, a nonempty single-line ordinary draft avoids the
empty-field answer path at :1788-1808. History Up can walk past the queued entry to the earlier delivered command
(:1814-1855). Enter on that nonempty recalled word runs Farhelm clear even while the question waits
(:1457-1499,2006-2049). No need for a current non-mid-turn vendor, a reconnect, or a fabricated desktop event. The same
pending-question gate keeps queued work from flushing on q6's return, conditional on that request remaining open.

### Retrying a restored agent /clear can discard unrelated queued prompts

Reviewer `queue/q11`, log line 51, reviewed `21123d0a545e5c3502fb3924dd0631ef3d02af7c`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1138-1164,1446-1479,2944-2953`

21123d0a545e5c3502fb3924dd0631ef3d02af7c source only. TLDR Retrying a restored agent /clear can discard unrelated queued
prompts. An advertised /clear selected from the agent rows is a prompt, as tests.rs:5180-5210 and slash.rs:437-450
establish. Send it and queue another prompt behind it. If the connection drops before delivery and a pending permission
now prevents flush, the new snapshot restores that text to the empty editor, without the menu or original command
identity (view.rs:1209-12,1350-58,1388-94,1520-31,2944-53). The note says “it is back in the editor” (304-305); Enter
then runs slash::typed (slash.rs:479 onward) and drains the queue (view.rs:1987-2018) instead of retrying the prompt.
History also restores plain command text (1782-1824). Keep provenance or require an explicit choice before treating
recovered prompt text as a destructive built-in.

Check reconnect with another prompt blocked by a pending question. This newly loses user-authored queued work; the
earlier built-in did not drain it.

Bucket highest.

Confidence confirmed by source.

possible_cover GUI direct_agent/CONTRACT.md:170-176 R-P8XKC addresses a typed exact built-in with the menu closed,
INTERNALS.md:266-269 R-51AQN keeps the menu closed for recovered prompts. Neither explains or expressly accepts
destructive reinterpretation on recovery.

R-A70GF CONTRACT.md:96-105 offers the user a choice to resend. proposed_drop false. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61. Same issue as slash:l11, count once. The original agent command is an ordinary
send (:1465-1499,1539-1551,1433-1437) so before_clear is false. A missing send puts plain text back at GUI
direct_agent/view.rs:1154-1179,2976-2985. A pending ask blocks :1369-1378,1407-1411 even on a mid-turn agent but not the
ready built-in at :2006-2049. Restoring text does not open the menu (R-51AQN INTERNALS.md:293-299). A prior explicit
built-in clear would instead leave such a missing send out of the editor and is unnecessary for this case. Distinct from
q6 and q15. Retain highest, proposed_drop false.
