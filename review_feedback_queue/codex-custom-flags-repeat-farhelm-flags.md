# Codex Custom flags that repeat a flag Farhelm adds are accepted and probably stop the launch

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In the launcher, Custom lets the user type Codex flags. If they include `--no-daemon` or
`--dangerously-bypass-hook-trust`, Farhelm adds the same flag a second time, and Codex probably refuses to start with an
error about a repeated option. The launcher refuses the comparable `--profile` duplicate with an explanation but says
nothing about these.

## Details

Bucket: `other`. At worst the launch fails visibly, and removing the flag fixes it. That Codex refuses the repeat is
unverified.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-agent-kind-1/l6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover for triage: the FILTER.md filter for harm whose route is not established,
because nobody has run Codex with either flag twice. Not applied, because the repository records the same parser
refusing a repeated `--profile`, and the reserved list contradicts R-QTED7's own definition whatever Codex does. R-EM332
and R-TYPC1 accept only a misplaced marker in a custom command.

Location: `crates/farhelm-supervisor/src/agent_kind/mod.rs:1875`.

CodexIntegration::farhelm_args (agent_kind/mod.rs, from 1873) always emits `--no-daemon`, and with hooks on (the
default) also `--dangerously-bypass-hook-trust --enable hooks`. The helm puts Custom words before that slot
(crates/farhelm-helm/src/launches.rs, recompose). validate_custom_options (launches.rs:800-822) refuses only -p and
--profile for Codex, although R-QTED7 (CONTRACT/launch-agent-options.md) defines a harness-reserved flag as 'one Farhelm
passes that harness itself'. The codex_invocation_configures_hooks docs (agent_kind/codex.rs) say of the bypass flag:
'Whether Codex tolerates the same flag twice is the vendor's business and unverified here; the downside of guessing
wrong is a launch that fails to start'.

Checks done: read the injection, the validator, the legacy refusal, R-QTED7, R-RA9ED, R-SDCTZ, R-TYPC1, R-0VWHZ, R-KRQ5X
and R-EM332; grepped the supervisor, helm and proto sources for no-daemon. No recorded observation of Codex given either
flag twice was found.

Missing premise: that Codex rejects the repeat. A comment at launches.rs:802-804 records Codex 0.177.1 refusing a second
--profile with 'cannot be used multiple times', which suggests a strict parser, but that is a different option.

What would settle it: running a supported Codex with each flag given twice. A fix: reserve both flags in
validate_custom_options.

Suggested bucket: other: the failure is visible and removing the flag fixes it. The bypass flag is a plausible thing to
type in a permissions field, more so than --no-daemon. Confidence: likely, on the missing premise.

possible_cover: R-EM332 excepts 'a custom Codex command that cannot accept `--no-daemon` (R-TYPC1)', which concerns
command launches with a misplaced marker, not Custom flags.

The legacy path does look at the user's words: `codex::hook_refusal`, reached through `inject_hooks`, leaves Farhelm's
hook flags out when the user already passes the bypass flag. New launches use `CodexIntegration::farhelm_args`, which
never looks.
