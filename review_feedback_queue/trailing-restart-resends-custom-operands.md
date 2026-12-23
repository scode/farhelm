# Restart sends the words after -- in Custom flags to the resumed conversation again

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

A user who puts text after -- in Custom flags (for example a standing first instruction) gets that text sent again on
every Restart, into the conversation that Restart resumes. For Muse, Restart may instead fail to start.

## Details

Bucket: `other`. An uncommon configuration, and the text is the user's own. The composed command is confirmed; what each
agent does with it is not.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `helm-config/f2`

With words after a bare -- in Custom flags, each Restart now hands them to the resumed conversation again as prompt
text, and Muse's resume may refuse them

Location: `crates/farhelm-helm/src/launches.rs:707` (findings log line 16).

Commit: a1c0e09cad9042d75a28431dcb1b3b153572c6d4 for Claude, Codex, Muse and OMP. Grok Build and Antigravity already
placed the selector before the tail.

Details: recompose builds resume as options, selector, {farhelm_args}, then the user's tail
(crates/farhelm-helm/src/launches.rs, the resume_arguments closure). The repository says these agents take a positional
prompt there: custom_positional_tail's doc, initial_prompt_arguments' '-- \<prompt>' form
(crates/farhelm-proto/src/launch.rs), and crates/farhelm-supervisor/src/agent_kind/mod.rs:1154 ('both vendors take a
trailing positional prompt, and a bare -- turns everything after it into that prompt's text'). So the resumed agent
receives the operand as a new prompt and may redo work. Before the commit the selector was itself behind the --, so
Restart did not resume at all; the new layout is better but adds the repetition. The doc of supports_initial_prompt
(crates/farhelm-proto/src/launch.rs) says Muse's 'resume subcommand accepts only a session reference', so a Muse resume
with an operand is likely refused after the old process has been stopped. New, Clone, Replace with and Restart with
compose this layout; plain Replace and agent clone copy the stored commands (crates/farhelm-helm/src/sessions.rs,
replace_session_inner and mode_from_source). R-P62NG promises that Restart never repeats the initial prompt, but that
covers Farhelm's own prompt field. R-DHX8N and R-Q5K2X specify the layout without naming this effect.

What the contracts record: CONTRACT/harness-codex.md (R-RA9ED, R-T7RS3, R-V0VJX) asserts that Codex reads words after --
as plain text; it records no observed run and says nothing about resume with an operand. CONTRACT/harness-muse.md
mentions -- only in R-HDBQ0's exception for older launches. CONTRACT/harness-antigravity.md does not mention it. No live
case passes an operand after --.

Exactly what stays unverified: that each of claude, codex, omp, grok and agy submits an operand given beside its resume
selector as a new message; and that 'muse resume \<id> ... -- \<operand>' is refused rather than ignored or submitted.

Verify: compare launch.resume_argv() for Codex Custom flags ['--', 'do X'] with each CLI's resume syntax.

Fix: drop the operands after -- from the composed resume command, or state the repetition as accepted in R-DHX8N or
R-Q5K2X and handle Muse separately.

Suggested bucket: other. Uncommon configuration, and the text is the user's own. Confidence: likely; the composed
command is confirmed from source, the vendor behaviour is not.

possible_cover: R-DHX8N (crates/farhelm-helm/src/launches/CONTRACT.md) specifies the layout.

proposed_drop: none.
