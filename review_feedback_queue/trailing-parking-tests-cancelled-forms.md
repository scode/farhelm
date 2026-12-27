# Four question parking tests use a startup state in which the host cancels forms

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Tests of returning to a waiting question never exercise the ready, running session that users actually return to.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-5/l11` at `crates/gui/farhelm-gui/src/terminal/set/tests.rs:6667`.

crates/gui/farhelm-gui/src/terminal/set/tests.rs:6600-6649 share helpers at 6667-6671 and 6714-6721. Both use
sent_while_starting (:6339-6374), a Starting snapshot with turn None (:6087-6099), then inject QuestionRequested alone
(:6172-6185). crates/farhelm-supervisor/src/direct_agent/acp.rs:4378-4395 cancels in either condition per R-FW5K0. A
regression specific to active-turn restoration can pass, and a valid readiness check would break all four. Use a ready
open turn and a separate outstanding prompt, holding back the acknowledgment or refusal until after the question
arrives. Check the return in that state.

Suggested bucket: other, test fidelity only.

Confidence: confirmed from source.

Possible cover: related to work-3/f1 but distinct test helpers and assertions.

Proposed drop: none
