# Guarded Codex now fails the daemon-isolation probe’s no-config assertion

Reviewed commit: 3edd3e9d732bf9fe29ac151b62ec94785bf8a7c8

## TLDR

The Codex isolation check rejects Guarded launches before it can test isolation.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `agents/l6`, log line 32, reviewed `3edd3e9d732bf9fe29ac151b62ec94785bf8a7c8`.

Location —
`crates/farhelm-proto/src/launch.rs:591-600 and crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs:220-250`

TLDR: The opt-in Codex drift check now rejects a correct launch before it can measure whether commands stay in their
session.

Details against reviewed commit: drift/base.rs:198-208,220-236 chooses permissions None and hooks off to isolate
--no-daemon. drift/mod.rs:1523-34,1571-1602 passes the selection to farhelm_helm::compile_agent_launch.
crates/farhelm-helm/src/launches.rs:472-476,493-495,611-620 and crates/farhelm-proto/src/launch.rs:497-512,591-600
normalize to Guarded and add a distinct -c with approvals_reviewer="auto_review". This agrees with R-MH24P and R-ANTM3.
drift/base.rs:249-253 explicitly rejects -c before reading ancestry. drift/mod.rs:1091-1106 returns an error on any
forbidden whole word, not only the pair. The negative control at base.rs:267 never runs when the child retains this
argv. Still present after 13c005d6e0c8d73e459d5969403545de47639e0c and retirement, tip base.rs:350-380. Use Custom with
the old literal permission flags (-a on-request -s workspace-write), preserve no -c and the negative control for R-RA9ED
(CONTRACT/harness-codex.md:95-103), and assert the compiled fixture before the real-agent case. Merely removing the
assertion leaves other possible daemon exclusions.

Bucket other (maintainer tooling).

Confidence confirmed source contradiction, assumes normal preservation of argv in /proc as the fixture expects. No live
behavior observed.

possible_cover unknown, proposed_drop false. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61.
drift/base.rs:25-30,174-181 calls the Codex-only probe separately from base_session's profile. :350-365 omits model,
effort and trust and turns off hooks. Helm launches.rs:460,599-606,2280-2284 and proto launch.rs:537-552,627-640 pin the
new default. If :380 were simply deleted, :397-405,441-463 would copy the new -c and reviewer value into the plain
negative control, filtering only --no-daemon and checking whole argv equality. The case at :1021-1037 tests copying, not
the actual compiled flags. Control would still need to run under the private daemon (:411-427). No evidence from this
source alone that the vendor would accept that control. This is one fixture defect, not a separate observed failure or
product violation. Other changed flags checked at tip. No second changed option reaches this control.
drift/mod.rs:1508-1519,1555-1572,1332-1342 sets fresh state and builds the control as plain_command.
service/core.rs:3202-3205 and supervisor agent_kind/mod.rs:729-743,784-786,1713-1721 restrict --standalone to OpenCode,
skip hooks here and keep --no-daemon on Codex. The recipe endpoint is absent (service/core/host_launch.rs:466-493 and
crates/farhelm-common/src/recipe_credentials.rs:32-44,57-61). No effort or trust overrides per helm
launches.rs:553-558,965-975.

R-ZW5KV crates/farhelm-supervisor/src/agent_kind/CONTRACT.md:163-174 explains why the probe must isolate the ownership
flag.

R-RA9ED does not require a live negative control to succeed under arbitrary configuration. The confirmed consequence is
loss of this check, not loss of process isolation. spec-lore/crates/farhelm-supervisor/src/agent_kind/HISTORY.md:33-41
records Codex rust-v0.163.0 excluded “CLI configuration overrides outside a narrow allowlist” and names features.hooks
and hooks.*. It does not establish the disposition of approvals_reviewer on the tested vendor version. Thus the control
copying the option is certain if the assertion alone is removed, while a resulting daemon refusal is speculative.
