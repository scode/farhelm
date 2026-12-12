# Tab can turn an agent command into Farhelm’s destructive clear

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Tab completion of an agent command ending in whitespace can turn it into a clear that discards queued work.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### Tab can turn an agent command into Farhelm’s destructive clear

Reviewer `slash/l2`, log line 58, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:463-464`

TLDR: Completing an agent command whose name ends with a space can erase the conversation and discard queued work
instead of sending the selected command.

Details: At the pinned tip crates/farhelm-supervisor/src/direct_agent/acp.rs:2054-2062,2753-2767 admits names unchanged
when transcript.rs:85-90 allows them. crates/farhelm-proto/src/direct_agent.rs:648-654,818-831 excludes controls, empty
and oversized IDs, not spaces. A name consisting of clear plus trailing space is distinct from the built-in. In the
reviewed source slash.rs:250-266,444,459-465 the agent row runs as a prompt but Tab adds another space, missing the
exact builtin check. view.rs:1761-1774,1652-1658 closes the resulting non-query (slash.rs:185-197), dropping identity at
slash.rs:631-638. Enter now runs typed at view.rs:1233-1242. slash.rs:484-492 trims and executes NewConversation. Tip
view.rs:1471-1494 guards only an open, picked row, so cannot help. Lines 2019-2053 drain the queue and dispatch even
during a turn. CONTRACT/direct-agents.md:228-247 R-QHC43 allows discard only for Farhelm’s clear.

R-51AQN direct_agent/INTERNALS.md:295-321 requires a completed agent command to remain the pick and be a prompt. No
stale frame or dismissal required. Preserve the originating command separately through completion or refuse ambiguous
completion and keep the draft.

Check whitespace names and unchanged queued work.

Bucket: highest.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: 21123d0a545e5c3502fb3924dd0631ef3d02af7c added guard for hidden/withdrawn picks only, not this case.
proposed_drop: false. Basis: cited source and contract above. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61:
Same issue as queue q15, count once. The user does not have to manufacture trailing spaces. A command name from ACP is
admitted untrimmed by commands_of and wire_id cited above. After filtering to the clear prefix, the shipped arrow key at
view.rs:1781-1786 selects the agent row behind the built-in (slash.rs:250-269,377-384). Plain Tab at view.rs:2060-2089
writes that completion, follows the resulting draft and drops the pick via :1926-1932 and slash.rs:631-638. Enter at
view.rs:1465-1499 therefore misses the queue patch's explicit-pick guard. Dispatch requires a live ready non-inert agent
(:2006-2019), which permits waiting work even mid-turn (:2022-2049, supervisor acp.rs:1254-1278). No claim that any
particular vendor supplies such a name.

R-51AQN direct_agent/INTERNALS.md:301-311,321-326 protects this user choice and distinguishes agent prompts. Independent
of queue q6, q7 and q10. Highest, confirmed via source, no coverage drop. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: Concrete queue premise on a current agent that accepts mid-turn prompts: a
pending permission request holds a new desktop prompt even then (view.rs:1369-1377,1407-1412,1549-1551,
direct_agent/tests.rs:611-652). The nonempty command draft bypasses the ask shortcuts (:1457-1463,1779-1793). In a pane
with room above the ask, Tab then Enter can still discard that queued text (:2019-2049).

R-QHC43 CONTRACT/direct-agents.md:48-55,238-243 distinguishes refusal to start a conversation from actual discard.

### A space at the end of an agent command name can turn Tab completion into a destructive clear

Reviewer `queue/q15`, log line 52, reviewed `21123d0a545e5c3502fb3924dd0631ef3d02af7c`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1452-1474,2028-2057`

21123d0a545e5c3502fb3924dd0631ef3d02af7c source only. TLDR A space at the end of an agent command name can turn Tab
completion into a destructive clear. The agent controls command names (supervisor
direct_agent/acp.rs:2054-2062,2753-2767); supervisor direct_agent/transcript.rs:85-91 and proto
src/direct_agent.rs:648-652,818-831 accept trailing ASCII space. A name spelling clear followed by space is listed as a
separate agent row, not an exact built-in (GUI direct_agent/slash.rs:155-159,248-270). Tab appends a space and closes
the menu because the completion has whitespace (slash.rs:186-197,459-465, view.rs:1894-1904,2052-56). close forgets the
agent choice (slash.rs:630-638). Enter thus bypasses the new guard; slash.rs:479-491 trims the spaces and returns
NewConversation, draining local and host queues (view.rs:1987-2017, acp.rs:1254-1283). The selected row promises to send
a prompt, without the built-in discard warning. Reject ambiguous advertised names or fail closed when completion would
parse as a destructive built-in.

Check agreement between row activation and Tab then Enter, including whitespace. This is an agent-controlled route to
deleting submitted work, with no timing requirement.

Bucket highest.

Confidence confirmed by source.

possible_cover R-P8XKC GUI direct_agent/CONTRACT.md:177-181 ignores trailing spaces in typed commands.

R-51AQN INTERNALS.md:274-284 protects the selected row. Neither authorizes agent-provided completion to substitute a
destructive command.

R-569FE CONTRACT/global.md:392-411 includes ordinary user mistakes and agent output. proposed_drop false. Additional
source check: crates/farhelm-proto/src/text.rs:86-119,136-155 preserves ASCII spaces unchanged, and GUI
src/components/text_input.rs:437-453 sets completion text and caret without a user edit. The advertised command path
uses SessionMetaUpdated (acp.rs:2054-2062). No agent behavior outside the supported stream is assumed. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61. Same issue as slash:l2, count once. GUI
direct_agent/view.rs:2060-2089,1465-1499,2019-2049 permits the completion, then dispatches from text.

R-51AQN INTERNALS.md:301-311,322-326 separates an agent prompt from local discard. The agent controls the accepted
spelling, no extra edit, redraw race or specific vendor behavior is required. Even a pending ask with a live ready
surface suffices to keep local work waiting (:1369-1378,1407-1411,2006-2019). Retain highest, proposed_drop false.
