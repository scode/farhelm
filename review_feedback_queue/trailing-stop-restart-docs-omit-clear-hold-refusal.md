# Docs page stop-restart-resume.mdx omits Restart refusal while /clear holds waiting prompts

Reviewed commit: b46c213c614a60f730f09db465a2e8504f5b707a

## TLDR

The "Stop, restart, and resume" docs page does not mention that Restart now refuses while `/clear` is still holding
prompts for the new conversation.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Docs page stop-restart-resume.mdx omits the new Restart refusal while /clear holds waiting prompts

Reviewer record `acp-clear-restart/l3` (finding, log line 9); location:
`website/src/content/docs/docs/using/stop-restart-resume.mdx:129-140`.

Revision of lead l3 into a docs blast-radius finding (`other`). Other spec-compliance checks (spec-for check: 0 errors
and no new warnings on touched rules; manifest honesty; R-8G7M0 move & HISTORY.md; summary-vs-detail conservatism;
comment scope) passed cleanly. Reviewed commit: b46c213c614a60f730f09db465a2e8504f5b707a Suggested bucket: other
Confidence: confirmed proposed_drop: none possible_cover: none Caveats: The docs page is an overview of Restart refusals
and does not misstate security or data-loss behavior; users still see the clear refusal text from the supervisor when
they hit the refusal. TLDR: The user guide for stopping and restarting Antigravity (ACP) sessions lists when Restart
refuses after `/clear`, but does not mention that Restart and Restart with now also refuse (even when idle or confirmed)
while `/clear` is still setting up a new conversation with prompts waiting to be sent. Details: Commit
`b46c213c614a60f730f09db465a2e8504f5b707a` updated `CONTRACT/sessions-restart.md` (R-BPTZ2),
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (R-BWGME), and
`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (R-BQ832) so Restart and Restart with refuse (with or without
consent) while a `/clear` holds prompts for the conversation it is setting up and the agent is running
(`direct_agents.rs:885-901, 2907-2912`). `scripts/spec-for` maps
`website/src/content/docs/docs/using/stop-restart-resume.mdx` to both `direct-agents` and `sessions-restart`. At lines
98-99 it states an idle agent is stopped and restarted without asking, and at lines 129-140 it enumerates the ACP
Restart refusals (explicitly naming the `/clear` unrecorded-conversation refusal at lines 137-140), without mentioning
the new held-prompts refusal or that stopping the agent gives them up. Fix: add a sentence or bullet in
`website/src/content/docs/docs/using/stop-restart-resume.mdx:137-140` noting that Restart and Restart with also refuse
while `/clear` is setting up a new conversation with prompts waiting to go to it, until they have been sent or the agent
is stopped.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `acp-clear-restart/l3` (finding), group `acp-clear-restart`, findings log line 9
