# A live Claude check may type into Claude's one-time question about bypassing permissions

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a machine where Claude has never been run without permission checks, Claude is expected to ask once whether to accept
that mode. This check would not recognize the question and would type its first prompt at it. A digit in the prompt
could then accept the mode on the user's behalf, or exit Claude and give a misleading failure.

## Details

Bucket: `other`. Whether the installed Claude shows this question for the flag Farhelm passes, and whether a digit
answers it, is unverified. Harm confined to maintainer tooling stays out of `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-drift-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover, judged insufficient. (review_feedback_queue/FILTER.md, "Harm whose route
is not established in shipped code")

Location: `crates/farhelm/tests/e2e/real_agent_capture/drift/subagent_rejection.rs:1062`.

execute launches Claude with LaunchPermission::Yolo (`subagent_rejection.rs:1062`) against the user's real Claude
configuration (no mirror is made for Claude here). Terminal::ready (`drift/mod.rs:749`) returns as soon as the screen
contains any marker in the profile's composer, and Claude's markers are 'claude code v' and '❯'. A menu that marks its
selection with '❯' satisfies that. `trust_prompt` and `trust_answer` know only workspace trust wording: `trust_answer`
handles 'no, exit' only when 'yes, i trust' is also on screen. `seed_parent` then calls `send_prompt`, which sends the
raw text 'Remember test label `FH<hex>`. ...' before it checks for an echo; the hex label usually contains digits. The
missing echo stops the Enter, not the digits.

Checks done: searched crates, CONTRACT, docs and .agents for the question's wording ('no, exit', 'i accept') and for a
saved acceptance; only workspace trust dialogs and the 'bypass permissions on' footer appear.
`docs/harness-drift-tests.md` lists no such prerequisite. Another YOLO Claude case, `prompt_delivery`, first waits for
the session to read idle, so it is less exposed.

Missing premise: that the installed Claude (2.1.341 or later) still shows this question for the flag Farhelm passes,
that it marks choices with '❯', and that a digit selects one. This comes from general knowledge of the vendor, not from
this repository. A screen capture of a first YOLO launch from a fresh Claude configuration would settle it. Fix if true:
recognize the question before typing and return CouldNotRun.

Reviewer's suggested bucket: other. Opt-in maintainer test, and only before that one-time acceptance.

Confidence: likely for the missing guard, unverified for the vendor behavior.

Possible cover: shares its shape with the Codex retirement-notice defect in the same readiness check
(`drift/mod.rs:226`), where ready also accepts a vendor question as the composer.

Added when recorded: an independent check found that the installed Claude Code 2.1.357 still contains the
bypass-permissions question (the strings `Yes, I accept` and `WARNING: Claude Code running in Bypass Permissions mode`),
and that this repository's captures show Claude marking numbered menus with `❯`. Whether the question appears for this
launch, and whether a digit answers it, is still unverified.
