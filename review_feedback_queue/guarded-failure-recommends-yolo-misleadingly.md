# The error of a failed Guarded start offers only YOLO and describes it wrongly

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user starts Antigravity (Farhelm) with the safe default, Guarded. The installed agent does not confirm a mode that
asks first, so Farhelm rightly refuses to start. The error ends: 'the agent runs in mode plan, and a YOLO launch runs it
in that mode.' That is the only way on it names, and it is wrong: YOLO runs the agent with its permission checks off.
Someone who reads that YOLO means plan mode may choose it. Starting again, updating the agent or using Antigravity in
the terminal are not mentioned. With an unknown mode the sentence says nothing at all: 'runs in a mode Farhelm could not
identify, and a YOLO launch runs it in that mode'.

## Details

Bucket: `other`. The failure itself is safe, the user still has to pick something labelled YOLO, and the one version
that was checked does not get here. It would be `highest` if a shipped agent is shown to fail Guarded from a restrictive
mode such as plan, because the text then talks the user out of the permission checks.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`guard_not_applied` (`crates/farhelm-supervisor/src/direct_agent/acp.rs`) builds the text for a start. A `/clear` can
still show it if an older Farhelm saved the session after switching conversations but before finishing setup (R-AE47K).
New clears keep the old conversation if Guarded fails and give a different warning.

A YOLO launch adds `--dangerously-skip-permissions` (`yolo_flag` in `crates/farhelm-helm/src/launches.rs`,
`CONTRACT/harness-antigravity.md`, `R-X38P6`). The test
`a_guarded_launch_that_cannot_be_guarded_fails_before_its_first_turn` in `direct_agent/acp/tests.rs` pins the sentence.

Verify by letting a driver test's agent report mode `plan` and refuse the switch, and reading the error.

Fix: say what to try first (start again, update the agent on that host, or use Antigravity in the terminal), and
describe YOLO last, as running the agent without permission checks. Change the sentence in the rule with it.

Confidence: confirmed from source for the text and the flag. Unverified: which versions of `agy` trigger the failure.
`efforts/direct-agent-experience.md` ('Review of antigravity-acp-mode-config') records version 1.6.1 confirming Guarded.
Possible cover: `R-3CZP5` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) requires the error to say 'that a
YOLO launch runs it in that mode'. It justifies the failure and gives no reason for this wording.
