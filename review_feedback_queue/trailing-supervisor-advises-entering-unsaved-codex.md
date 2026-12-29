# The supervisor advises entering an unsaved Codex chat ID that Restart with cannot use

Reviewed commit: 7ed2e742425434ed5f4afe4b07cfb2f18b84060e

## TLDR

After losing the host of a newly confirmed Codex conversation before it is recorded, a restart refusal tells the user to
enter that ID manually. The suggested recovery fails if no session saved that root.

## Details

Review chat-3/l9 at 7ed2e742425434ed5f4afe4b07cfb2f18b84060e

Static analysis in crates/farhelm-supervisor/src. direct_agent/codex/input.rs:626, codex.rs:1510 make a confirmed fresh
root reportable. Checkpointed confirmation and durable capture are separate (store/CONTRACT.md R-W5NN8). If capture
fails and the host goes, service/status.rs:737–754 and agent_kind/mod.rs:3154–3170 accept a plausible ID.
service/core.rs:14526–14530 returns core/direct_agents.rs:1093–1109 directly, before inspection. But
core/resume_goal.rs:72–80,235–241,293–295 require a matching saved row even for a named restart. A fresh root unique to
this run has none. Compare crates/gui/farhelm-gui/src/session_list/restart.rs:297–308 which correctly distinguishes
these IDs. Retain the ID but qualify the advice for goal-inspected launches per CONTRACT/session-view.md R-1DHJ0 and
CONTRACT/harness-codex.md R-93YG7. Check the two-ID wording at direct_agents.rs:1069 too.

Suggested bucket: other, misleading recovery guidance, no incorrect launch. Confidence: confirmed at the supervisor
reply boundary by source, no runtime observation.

Possible coverage: R-C34JG requires naming the ID but does not require claiming it works.
