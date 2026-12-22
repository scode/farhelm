# The focus rule for refused questions still says a fresh Enter retries at once

Reviewed commit: b0f6112436cd59e7108ffe899fa2f1cc6779ddaf

## TLDR

Spec text: after a refused action, a confirming press now does nothing until the refusal is on screen. One rule in the
same file still says such a press retries the action, deletions included, without mentioning the wait. Someone reading
that rule alone could take the new protection for a bug.

## Details

Bucket: `other`. Spec text only; the code and R-VMEW7 agree.

From the trailing review of `ee83080ac531a020e31579c8274936a4ec8ba21a..b0f6112436cd59e7108ffe899fa2f1cc6779ddaf` (run
`e8b5f226-58d4-447b-8d4a-899122f1c799`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only.

### R-53Q3V in the prompt contract

Reviewer record `session-prompts-consent/f5` (finding, log line 16); location:
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md:450`, summary at `:101`.

- Introduced by: `19cf53f494a8c9a3192599db04477ab85c4d4d32` (#5941), which changed the behavior and R-VMEW7 and left
  this rule as it was
- Confidence: confirmed by source and spec text
- Proposed drop: none
- Possible cover: R-VMEW7 states the correct behavior but does not correct R-53Q3V. The queued plan
  `act-on-shown-frame.md` edits R-GYPW2 and R-45WFZ and lists R-53Q3V only as a rule to respect.

R-53Q3V's detail says "the refusal leaves focus on the re-armed answer. A fresh Enter there retries the action
(including a deletion) even if the intervening press tried to dismiss the question." Its summary says "even on the
re-armed answer where a fresh Enter retries." `Prompt::settle` (`prompt.rs`) now counts a refusal as a new wording, and
`Prompt::answer` ignores every answer but Cancel until that wording is shown.

Related and less serious: R-S3PJN (`crates/gui/farhelm-gui/src/components/CONTRACT.md:541`) says `prompt::when_shown`
"asks for one frame per reword". A refusal now asks for one too, and other callers already did before.

Fix: in R-53Q3V's detail write "Once the refusal is on screen (R-VMEW7), a fresh Enter there retries the action ...",
and in its summary "... where a fresh Enter retries once the refusal is shown (R-VMEW7)". Describe `when_shown` in
R-S3PJN as a one-shot frame callback for actions and answers that must wait to be shown (R-TS3VJ).
