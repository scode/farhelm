# Two consent rules misstate when Replace refuses and how long an accepted gap lasts

Reviewed commit: b0f6112436cd59e7108ffe899fa2f1cc6779ddaf

## TLDR

Spec text: the consent rules are wrong in two places about what happens when a session changes under a confirmation. One
says a refused Replace always leaves a second session behind, although some refusals happen before anything is created.
The other makes an accepted gap sound as if it lasts an instant, when it lasts as long as the question or launcher stays
open. Someone relying on either could misjudge the risk or "fix" correct code.

## Details

Bucket: `other`. Spec text only; the running behavior is unaffected.

From the trailing review of `ee83080ac531a020e31579c8274936a4ec8ba21a..b0f6112436cd59e7108ffe899fa2f1cc6779ddaf` (run
`e8b5f226-58d4-447b-8d4a-899122f1c799`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only.

### R-SBZ3E and R-MSEN9 in `CONTRACT/destructive-consent.md`

Reviewer record `session-prompts-consent/f4` (finding, log line 15); locations: `CONTRACT/destructive-consent.md:27`,
`:92` and `:169`.

- Introduced by: `4426af814e3bc65e5b0edadae83849d64ae48dca` (#5945) added the "1-frame" wording, and
  `f4b82d9f10312da4619f4a3377becca3c0861c84` (#5952) extended it to bulk questions. The R-SBZ3E text is older
  (`544980eba`, #5188), as is the R-2PHC8 text that contradicts it (`597ed2aed`, #5345).
- Confidence: confirmed by source and spec text
- Proposed drop: none
- Possible cover: none. The landed plans `replace-with-failed-run-pin.md` and `bulk-modal-failed-run-spec.md` wrote the
  "1-frame" wording while reconciling R-MSEN9.

1. R-SBZ3E's detail (`:169`) says "A Replace has already created its new session by the time of a refusal and reports
   both sessions", and its summary (`:27`) repeats it. The helm's `replace_session_inner`
   (`crates/farhelm-helm/src/sessions.rs`) checks a named failed run, and for a bulk Replace the whole precondition,
   before creating anything. R-2PHC8 (`CONTRACT/sessions-lifecycle.md`) says so too: "single Replace refuses up front
   before creating anything". So does R-QT4W7 (`crates/farhelm-helm/src/sessions/INTERNALS.md`).
2. R-MSEN9's detail (`:92`) calls the accepted same-text failed-run gaps "1-frame". One frame is how long the protection
   lasts. After it, the unseen change stays authorized until the user answers, as the cited rules say: R-G7ACS "Confirm
   covers it once a reworded frame is on screen", R-2PHC8 "one frame later Launch authorizes stopping the newer run".

Suggested wording from the reviewer:

- R-SBZ3E detail: "A Replace refused before its create has created nothing: the helm checks a named failed run first,
  and for a bulk Replace the whole precondition. A Replace refused at the source's removal has already created its new
  session, and reports both sessions." Its summary needs the same limit.
- R-MSEN9 detail: "except for two accepted gaps, where a newer failed run with unchanged words is covered from the first
  frame shown after the change for as long as the question or launcher stays open: open bulk Stop, Delete, and Stop and
  suspend questions, R-G7ACS, and an open Replace with launcher before submission, R-2PHC8".

"1-frame" appears nowhere else in `CONTRACT/` or `crates/`.
