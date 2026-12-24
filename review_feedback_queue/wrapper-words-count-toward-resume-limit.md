# A wrapper prefix over about 60 words is accepted, but every launch that uses it is refused

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm accepts a wrapper command of up to 256 words and saves it in templates and remembered setups. Starting an agent
with one longer than about 60 words fails with 'resume command has N elements, exceeding the 64-element limit', although
the user never wrote a resume command and the wrapper passed its own check.

## Details

Bucket: `other`. The launch is refused before anything is started or stopped, and a wrapper script works around it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-launch-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Both rules set the wrapper limit at 256 words; no rule found mentions the 64-element
limit. (CONTRACT/launch-agent-options.md R-2EJVX; crates/farhelm-proto/src/launch/CONTRACT.md R-NQHRB)

Location: `crates/farhelm-proto/src/session_launch.rs:872`.

`CreateFields::check` (`crates/farhelm-proto/src/session_launch.rs:865-878`) counts every element of
`SessionLaunch::resume_argv` and refuses more than `RESUME_TEMPLATE_ELEMENT_CAP` = 64
(`crates/farhelm-proto/src/lib.rs:1726`). For an agent launch that argv is the composed one (`session_launch.rs:742`),
and the helm's recompose starts it with every raw wrapper word (`crates/farhelm-helm/src/launches.rs:556, 901`), so
wrapper words, the agent's own options and Custom flag words all share the 64. `check_wrapper_prefix` allows 256 words
(`crates/farhelm-proto/src/launch.rs:1186, 1195-1210`) and is the check that templates, remembered prefixes,
configuration bundles and compile use. The supervisor enforces the cap in exactly three places: every create
(`crates/farhelm-supervisor/src/service/handlers.rs:394-409`, through CreateFields), Restart with
(`crates/farhelm-supervisor/src/service/core.rs:3900-3907`) and a named start (`core.rs:1957-1959`, whose message says
only that it 'exceeds the launch request bound'). None subtracts the wrapper prefix. Plain Restart does not apply it.
Intent: the cap arrived in 8ff8cb203 (2026-08-01) for a hand-written resume template; wrapper prefixes arrived in
c186d5e45 (2026-10-18). Its comment (`crates/farhelm-supervisor/src/store.rs:3663-3672`) still justifies 64 as 'far
beyond every real resume invocation (claude --resume {conversation} is three)', and `handlers.rs:386-389` gives the case
it targets as thousands of empty elements. The 256-word limit came later, in 8c3b48f69 (2026-12-22), whose message does
not mention the 64.

Route: a wrapper with many words, for example a container or sandbox command with many mount and environment options,
entered in the launcher or a template, then Launch. The launcher crate has no reference to the cap, so nothing warns
before the refusal. Tests of the cap (`handlers.rs:10148`, `core.rs:19917`) use written command launches only;
`a_stored_wrapper_prefix_over_the_limits_still_restarts` (`core.rs:20251`) uses 257 wrapper words with a resume command
but seeds the row directly, so no test creates a session with a wrapper between the two limits.

Verify by following `resume_argv` from recompose into `CreateFields::check`.

Fix: in all three places count only the elements after the wrapper prefix (selection.wrapper_prefix length), which has
its own limit.

Confidence: confirmed from source; not run. How many users have wrappers this long is not established.

Possible cover: none found in the spec. R-2EJVX (`CONTRACT/launch-agent-options.md:32`) and R-NQHRB
(`crates/farhelm-proto/src/launch/CONTRACT.md`) set the limit at 256 words; R-34SJ0, R-AR07K and R-D11RG describe only
the 64 KiB bound, and no spec text found mentions 64 elements.
