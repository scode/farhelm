# An ACP clear racing Restart can leave a retained undelivered prompt without its warning after replay

Reviewed commit: 04859e8ee34e28a8cfb28581b501c1767db463dd

## TLDR

A restart during a conversation switch can restore a message under Up without showing the warning that the agent never
received it.

## Details

Review lifecycle-8/l6 at 04859e8ee34e28a8cfb28581b501c1767db463dd

In crates/farhelm-supervisor/src/ the new direct_agent/runtime.rs:3291-3307 takes the whole transcript at decision time,
warnings included. Start with one undelivered prompt and its warning. An ACP clear that opens after this read but before
close moves the list aside and resets the transcript (:2633-2644). Until checkpoint acceptance (:2398-2400),
settled_copy at :1973-1989 still carries the prior list. prompts.rs:461-481 warns only on eviction during that merge.
restart_warnings at runtime.rs:3383-3392 sees the new empty transcript.
service/core/direct_agents.rs:1263-1272,4390-4407 permits closing an idle connected agent without waiting for the
opening checkpoint. With no new capture, an unnamed Restart uses the decision transcript at :1185-1197, with its old
warning ABOVE the separator added at :1161-1173. A successful session/load repeats only warnings below that separator
(runtime.rs:2692-2694), losing this one despite direct_agent/CONTRACT.md:3010-3016 R-ACCKR. Compare
runtime/tests.rs:1347-1386 with service/core/tests/direct_agents.rs:3019-3042, which never combines the retained prior
list and warning. Keep warnings separate for the chosen old history when its pre-clear list survives close, preserving
close-time settlements once. The previous code also risked losing this warning by discarding the decision warnings.
#6958 changes the decision copy and explicitly specifies this case but does not fully fix it.

Suggested bucket: other, missing warning, prompt text remains recoverable. Confidence: confirmed by source for close
before checkpoint acceptance and a load continuation. The decision at service/core/direct_agents.rs:4212 precedes
multiple awaits. runtime.rs:3206-3210 withholds capture, :3911-3926,5020-5028 still show a connected core, and :7010
onward saves asynchronously. direct_agent.rs:241-244 appends only separately held warnings and copies the list without
rebuilding any. transcript.rs:1572-1581 stops at the separator. No runtime observation. Discovery 3 qualification: use a
warning already in an idle run before the user requests /clear, e.g. one carried into the run by Restart.
runtime.rs:2735-2740 clears the repeat vector on issuing that request. The repeat at :2647-2649 cannot replace this
warning. messages-10/l11 instead concerns a new loss discovered while adopting an inherited pending clear, then another
adoption after saving that loss. Persisting its repeat vector alone would not fix this Restart path. No second adoption
is needed here.

Possible coverage: R-BQ832 permits choosing the earlier transcript, not losing warnings for still-listed messages.
