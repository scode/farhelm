# An agent's Restart card does not say whether the session is working, and 'If busy: Cancel' is ambiguous

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to restart another session. The card says "If busy: Cancel" or "If busy: Stop it first", and nothing about
whether the session is busy now. In the first case the user presses Allow, the card goes, and nothing restarts, because
the session is working. Only the agent hears why. In the second case Allow cuts off work that the card did not mention.

"Cancel" can also be read the wrong way round, as cancelling the busy agent's work. It means that the restart will not
happen. A careful user may deny a harmless request because of it.

## Details

Bucket: `other`. The usual result is a wasted press or a denied safe request. With "Stop it first" the user can end
running work unaware, but the agent's conversation resumes, so this is not put in `highest`.

The fact is built from `stop_if_running` alone (`crates/gui/farhelm-gui/src/approvals/model.rs:597-612`). The helm's
restart path checks only that the launch can be restarted before it asks
(`crates/farhelm-helm/src/agent_requests.rs:741-835`), although `cached_launch` (`3187-3194`) reads the cached session
that also holds its status. The supervisor refuses a restart of a working agent without consent after the Allow
(`refuse_unconsented_stop` in `crates/farhelm-supervisor/src/service/core.rs`). An agent's Delete is stricter: a running
target without consent is refused before any card (`agent_requests.rs:3056-3115`).

A fix sends the target's status and says on the card that it is working now. The words could be "don't restart" and
"stop the agent, then restart". Refusing before the card when the target is known to be working and the agent gave no
consent matches Delete. The target may also finish while the card waits, so showing the state may serve better than
refusing.

Confidence: confirmed from source for the missing state. That "Cancel" is misread is a judgment.

Coverage: `R-CRBR1` and `R-B9YFG` specify the later refusal and not the card. `agent-restart-card-omits-fresh-start.md`
in the queue is about another missing fact on the same card.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
