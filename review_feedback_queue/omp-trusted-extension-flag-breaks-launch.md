# OMP with --trusted-extension in Custom permission flags probably fails to start

Reviewed commit: affc0f2aa40ec2f016bef5e6e69967426ef97296

## TLDR

In the launcher, Custom lets the user pass OMP their own permission flags. If one is `--trusted-extension`, Farhelm
accepts it and then adds an extension of its own with `-e`. According to Farhelm's own code comments, OMP refuses the
two together, so the session would fail to start. Farhelm says nothing beforehand about the conflict.

## Details

Bucket: `other`. It needs a rare flag, the launch fails visibly, and removing the flag recovers it. Nothing is lost.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed, and OMP was not run.

Coverage check when recorded: not covered. `omp-custom-system-prompt-overridden.md` (`fix spec+code`) and its plan
`agents-start-behind-wrappers` add a check for OMP's Custom flags, but for `--append-system-prompt` only. No accepted
gap, TODO.md entry or BUGS.md entry covers it.

Location: `crates/farhelm-helm/src/launches.rs:782` (`validate_custom_options`) and
`crates/farhelm-supervisor/src/agent_kind/mod.rs:915` (`reporter_extension_args`)

The helm composes an OMP launch with the user's Custom words first and `{farhelm_args}` after them.
`validate_custom_options` refuses conflicting flags for Codex, Claude and Grok Build with an explanation, and accepts
anything for OMP. The supervisor then fills `{farhelm_args}` through `OmpIntegration::farhelm_args` and
`reporter_extension_args`, which adds `-e` and Farhelm's extension without seeing the user's words.

The code for older sessions knows about the conflict. `omp_injection_decision` (`agent_kind/omp.rs`) adds nothing when
the command has `--trusted-extension`, because "OMP refuses to combine it with `-e`/`--extension`/`--hook`, so appending
Farhelm's extension would turn a valid launch into an error before the session starts". The test
`omp_trusted_extension_launches_are_left_completely_unchanged` (`service/core.rs:35578`) pins that. Only sessions from
before launch kinds still take that path (`legacy_hook_injection`). New launches lost the exception.

Resume is affected in the same way, since its command carries the same words. With conversation reporting for OMP turned
off (`FARHELM_AGENT_HOOKS`), nothing is added and the flag should work.

What the rules say: R-QTED7 (`CONTRACT/launch-agent-options.md`) reserves only flags that Farhelm passes itself, which
this one isn't. Refusing it with an explanation would need the rule widened to flags that conflict with Farhelm's.

Verify: launch OMP with Custom flags `--trusted-extension <path>` and read its terminal. A unit test can already show
that the composed command holds both flags.

Fix: refuse the flag for OMP in `validate_custom_options` with an explanation, in the same change as
`--append-system-prompt`. The alternative is to leave out Farhelm's extension for such a launch, as the older code did,
which costs the session its conversation tracking and Restart.

Confidence: confirmed from source that both flags end up in the command. That OMP refuses the combination is the
repository's statement, not an observation, and OMP's own message is unknown.

Possible cover: R-QXYF0 (`CONTRACT/harness-omp.md`). Its summary says that Farhelm does not check that its extension
fits "so a misfit is the user's to fix", for OMP agent launches too. Its detail speaks only of command launches, and
neither mentions Custom flags.
