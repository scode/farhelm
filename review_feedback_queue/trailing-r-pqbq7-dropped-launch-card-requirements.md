# Spec text: tightening R-PQBQ7 dropped launch-card command, resume-command, and agent-choice requirements

Reviewed commit: 26f15b72e18f8c6c420a73599f9c97acb5a7d223

## TLDR

No shipped code is broken today, but tightening product rule `R-PQBQ7` deleted the sole specification requirements that
agent-launch approval cards display the full command, resume command, agent choices, and prompt/wrapper approval scope,
risking future approval-card regressions (borderline `highest`/`other`).

## Details

Bucket: `highest`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Tightening R-PQBQ7 in CONTRACT/agent-cli-approvals.md dropped launch-card requirements (full command, resume command, agent choices, prompt/wrapper approval scope) without moving them to detail

Reviewer record `spec-mod-gui/f1` (finding, log line 12); location: `CONTRACT/agent-cli-approvals.md:107`.

Turn 2 revision: confirmed across the full `CONTRACT/agent-cli-approvals.md` (lines 1-802),
`CONTRACT/agent-cli-launch.md`, `crates/farhelm-helm/src/agent_requests/CONTRACT.md`, and
`crates/gui/farhelm-gui/src/approvals/{CONTRACT,INTERNALS}.md` that no other rule states the requirement for an ordinary
launch approval card to display the agent's choices or the full command and resume command (`R-Z7K9Q` covers only
template write cards, `R-AWCHE` covers only shell launch cards, `R-H87KX` covers only wrapper prefix cards;
`agent_requests/CONTRACT.md` `R-Q6W9B` covers only helm wire-encoding of prompt/named-conversation/wrapper cards, not
the product-part UI display rule). Reviewed commit: 26f15b72e18f8c6c420a73599f9c97acb5a7d223 Suggested bucket: highest
(uncertainty: shipped code and existing tests in `approvals/model_tests.rs` still enforce showing both commands and
conversation IDs on prompt/wrapper cards, so there is no current code bug; however `R-PQBQ7` is a Category 1
security-critical approval-card rule under `.agents/spec-compliance-review.md`, and losing the sole spec requirement to
show the full command, resume command, and agent choices could lead a future reader or agent refactoring approval cards
into omitting executable commands/options the user is approving; under `review_feedback_queue/AGENTS.md` "Priority
buckets", if a spec omission still guarded by passing unit tests is treated as non-security documentation maintenance
rather than a security-misleading doc error, this would move to `other`) Confidence: confirmed proposed_drop: none
possible_cover: none Caveats: Existing unit tests (`a_command_launch_card_shows_both_commands_and_its_claim`,
`an_agent_launch_names_its_permission_in_one_line`,
`named_launch_cards_show_the_full_conversation_with_prompt_and_wrapper`) still pass and are listed under `R-PQBQ7`'s
`enforced_by`; the defect is that the authoritative product spec text itself lost these obligations when the summary was
shortened without migrating them into `## Rules`. TLDR: The product spec for agent launch approval cards no longer
requires cards to display the full command, the resume command, or the agent's launch choices, nor explicitly states
that prompt and wrapper approval cards for a named launch must show the conversation ID. Someone updating approval cards
from the spec could omit executable details the user needs to see before clicking Allow. Details: In commit
`26f15b72e18f8c6c420a73599f9c97acb5a7d223`, `CONTRACT/agent-cli-approvals.md:107-108` shortened `R-PQBQ7`'s summary
from: "A launch card shows the target host, the folder (or the previewed checkout directory and repository), the agent
and its choices or the full command and resume command, and whether it is YOLO. Every approval for a launch naming a
conversation, including a prompt or wrapper approval, shows the full, labelled, escaped conversation ID. A window that
cannot show that target cannot approve the launch." to: "A launch card shows host, folder/checkout, agent/command, and
YOLO; any approval naming a conversation shows the full, labelled, escaped conversation ID, and a window unable to show
that target cannot approve (detail)." No edit was made to `### R-PQBQ7: The launch card`
(`CONTRACT/agent-cli-approvals.md:525-539`), which only says: "For a managed checkout the folder is the exact previewed
directory and the source-qualified repository. The conversation ID gets its own label even when it also appears in the
command. For Antigravity (ACP), the command is the same for a fresh start and a named start (R-JE2Q9). The ID tells you
which conversation will receive the first message, if any (R-2Q33Z)." Consequently:

1. The requirement that a launch card show the agent's choices OR the full command AND resume command disappeared from
   both summary and detail (the summary now says only `agent/command`, and `(detail)` points to text that never mentions
   choices, full command, or resume command), and no other rule in `CONTRACT/agent-cli-approvals.md`,
   `CONTRACT/agent-cli-launch.md`, `agent_requests/CONTRACT.md`, or `approvals/CONTRACT.md` states it.
2. The explicit clarification that "Every approval for a launch naming a conversation, including a prompt or wrapper
   approval" must show the conversation ID was narrowed in the summary to "any approval naming a conversation" without
   placing the prompt/wrapper approval scope in `### R-PQBQ7`. This violates both the commit's stated invariant ("moving
   any detail that previously lived only in `## Summary` into `## Rules` first so no product obligation is lost") and
   `.agents/spec-compliance-review.md` ("Spec edits" and Category 1 security-critical rules in
   `CONTRACT/agent-cli-approvals.md`). Verification: Inspect `CONTRACT/agent-cli-approvals.md:107-108` and `525-539`
   against commit `26f15b72e18f8c6c420a73599f9c97acb5a7d223~1`. Fix: Add the migrated obligations into
   `### R-PQBQ7: The launch card` (explicitly requiring the target host, folder or previewed managed checkout directory
   and source-qualified repository, the agent and its choices or the full command and resume command, YOLO status, and
   that every approval for a launch naming a conversation — including prompt and wrapper approvals — shows the full,
   labelled, escaped conversation ID, and that a window unable to show that target cannot approve the launch), and keep
   the summary conservative (e.g., naming choices/full & resume command).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-gui/f1` (finding), group `spec-mod-gui`, findings log line 12
