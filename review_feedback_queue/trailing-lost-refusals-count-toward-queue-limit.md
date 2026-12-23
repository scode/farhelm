# Prompts whose refusals were lost keep counting against the queue limit

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

Two large prompts are refused and the refusals are lost. The agent is idle, but a third large prompt is refused with
'Queued prompts exceed the size limit. Try again once the current turn finishes.' No turn is running, so waiting does
not help. A smaller prompt or a reconnect clears it.

## Details

Bucket: `other`. The draft is kept, and a smaller prompt or a reconnect gets past it, but the advice given is wrong.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `gui-prompts/c5`

Large prompts whose refusals were lost keep counting against the queue limit, so the app can refuse a new prompt that an
idle agent would take

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:3387` (findings log line 25).

Commit: the count of unsettled prompts predates the range (not traced to a commit).
c7807bec105be6b3f62bed156fc139d31ce97c67 rewrote the contract text that this contradicts.

Details: takes_prompt_now (view.rs:3338-3348) returns false while any in-flight prompt has queued set, and, for an agent
that takes none mid-turn, while any is in flight. send_prompt then calls queue_would_refuse, which counts every
in-flight prompt with queued set (3387-3412) toward 16 prompts and 128 KiB. A prompt whose refusal was dropped past the
backlog of 16 (crates/farhelm-supervisor/src/service/direct_stream.rs:80) stays in flight. The supervisor holds none of
them and gives a prompt to an idle agent without checking the bound (crates/farhelm-supervisor/src/direct_agent/acp.rs,
on_input). R-A70GF says such a prompt 'holds up no later prompt'. Dropping needs more than 16 undelivered refusals at
once; refused interrupts and settings count too. Verify by reading those functions in order. Fix: judge the bound from
the supervisor's last report when it shows an idle agent with an empty queue, as prompt_on_its_way does, or correct the
message and the rule.

Suggested bucket: other; the draft is kept and there is a way out, but the advice is wrong. Confidence: confirmed by
source; not executed.

possible_cover: R-A70GF's accepted gap for a dropped refusal, which lists the stuck row, the activity line and Escape,
and says the opposite about later prompts.

proposed_drop: none
