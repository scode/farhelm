# A user's --append-system-prompt in OMP Custom flags is silently replaced by Farhelm's

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In the launcher, Custom lets the user pass OMP their own flags. If one is `--append-system-prompt` with their
instructions, for example limits on what the agent may touch, Farhelm's own copy of that flag comes later and replaces
it. The agent never sees the user's text, and nothing says so.

## Details

Bucket: `other`. What is lost is instruction text to a model, not an enforced limit, in a field meant for permission
flags. A reading of the instructions as a safety limit would raise it. That OMP keeps only the last flag is the
repository's statement, not an observation.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-agent-kind-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: FILTER.md's filter for harnesses without first-class support does not match: losing the
user's instructions is not a missing Resume offer, imprecise status, a diagnostic or a harness-side warning.

Location: `crates/farhelm-supervisor/src/agent_kind/mod.rs:1753`.

Claude's `--settings` in Custom flags has the same cause and a more serious result; it is recorded separately.
OmpIntegration::farhelm_args (mod.rs:1753-1760) calls reporter_extension_args, which gets no view of the user's words.
The doc on appended_instructions (mod.rs:876-878) says 'OMP keeps only the last such flag'. The helm puts Custom words
before `{farhelm_args}` (crates/farhelm-helm/src/launches.rs, recompose), so Farhelm's flag is the last. The legacy path
handles this: omp::inject_hooks (agent_kind/omp.rs, the `pointer` check) leaves Farhelm's pointer out when the user's
argv has the flag, because 'a second occurrence would silently replace the user's instructions with Farhelm's pointer'.
New launches do not. validate_custom_options (launches.rs:823-835) accepts the flag for OMP. Happens only when agent
instructions are on (AgentInstructions::On). Pi shares reporter_extension_args but offers no Custom flags; a command
launch declared as OMP collides when the user writes the flag before `{farhelm_args}`.

How to verify: the argv order is settled by source. That OMP keeps the last occurrence is the repository's statement,
not an observation.

Fix: refuse the flag in Custom with a message, or pass the user's text and Farhelm's in one value.

Suggested bucket: other: these are instructions to a model, not an enforced limit, and the field is meant for permission
flags. Confidence: likely, on the vendor premise.

possible_cover: none found; R-QTED7 lists reserved Custom flags for Grok and Codex only.
