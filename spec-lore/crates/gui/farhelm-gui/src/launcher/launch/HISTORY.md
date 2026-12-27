# History: crates/gui/farhelm-gui/src/launcher/launch

## Decisions

- 2026-12-27 (R-81NH1, R-0N5E1) Decision 2 of `direct-agent-codex` bound permission to resume autonomous work to the
  inspected launch. A YOLO answer can change that launch, and a draft can appear on the source while the question waits.
  That is why a retry gets a new inspection and an answer still checks the source locally.

- 2026-12-26 (R-EY9J7) The maintainer chose to let users copy the first message after a failed start. Acceptance can
  close the launcher before the agent ever sees the text. Keep it in desktop memory and warn when delivery is uncertain.
  See the triage decision for `undelivered-initial-prompt-lost.md` in #6855.

- 2026-12-26 (R-JKVMN): The maintainer confirmed that the permanent YOLO answer keeps the same checkout as either
  one-time answer. The same repository and name can yield a different folder, so the launcher checks the path before
  saving and again before dispatch. Only a wake started by the answer can allocate a new folder, and only if the form
  said it would. Source: Q1 of the launch-answers-tell-the-truth review, adopted in the `hold-yolo-to-checkout` plan.
