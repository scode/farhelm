# Input accepted on a host's old connection after the reattach snapshot misleads the app

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

The helm restarts, or its link to a host is redialed, just after you send a prompt or take one back. (1) A sent prompt
can be put back in the editor as 'Connection dropped before this prompt was received' and then run anyway; Enter runs it
twice. (2) A take-back can remove the prompt from the queue while its text comes back nowhere, with no note.

## Details

Bucket: `highest`. The second effect loses the text of a prompt the user took back. If the exemption for something the
user can recreate in a moment covers prompts, this is `high`, which is also what the first effect alone would be. The
`direct-agent-prompt-ids` plan report told the maintainer about the first effect and recommended leaving it until seen;
the second is new. `prompt-ids/c12` confirmed the supervisor side. An independent check found the bucket ambiguous for
the second effect and put the first alone outside `highest`.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `gui-prompts/l9`

When the helm restarts or redials a host, a prompt just sent can run after being put back as not received, and one just
taken back can lose its text

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:2796` (findings log line 41).

Commit: the attach order was not traced to a commit and I take it to predate the range.
c7807bec105be6b3f62bed156fc139d31ce97c67 gave the app the ID that could correct the first effect and does not use it.

Details: This needs the new attach to use a different helm-to-host connection from the old one. On one connection attach
and input are handled in order, so an ordinary app reconnect through the same helm has no gap. handle_attach takes the
snapshot first (crates/farhelm-supervisor/src/service/handlers.rs:1891), then awaits a writer slot and the attachments
lock, and only then removes the old attachment. Until then input buffered on the old connection is still accepted
(crates/farhelm-supervisor/src/service/direct_stream.rs, route_input), because admit_helm
(crates/farhelm-supervisor/src/service/agent_relay.rs:561) retires old links only when the owner changes.

Effect 1: the prompt is absent from the snapshot, so went_live runs settle_stale and hands it back before its echo or
queue update arrives. settle_in_flight (view.rs:2796) then finds no entry for the ID and returns, so the note stands.

Effect 2: the snapshot still lists the prompt, so settle_stale (view.rs:2937) takes the pending take-back out and, as
has_prompt is true, restores nothing. The live update naming it retracted follows, but queue_updated (view.rs:2867)
finds no pending take-back and restores nothing. The prompt leaves the list.

Fix: take the catch-up again under the attachments lock once the old attachment is gone. That closes both. An app-side
correction by ID would have to cover the take-back as well as the prompt.

Suggested bucket: highest, uncertain. Effect 2 loses the text of a prompt the user wrote, by an established route. It is
high if the 'user can recreate in a moment, such as unsaved form input' exemption is meant to cover prompts, as for l1.
Effect 1 alone is high. Confidence: confirmed by source for the order and both effects; nothing was executed, and how
often buffered input lands in the gap is unknown.

possible_cover: none found. prompt-ids also found no rule accepting the gap (it checked R-A70GF and R-96PYD). l4 is the
same wrong wording from a different cause.

proposed_drop: none
