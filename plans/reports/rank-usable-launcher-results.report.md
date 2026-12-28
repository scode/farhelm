### What this was about

Typing `farhelm` and pressing Enter in Replace with could select a folder that Farhelm would immediately refuse. When
the folder is fixed, agents that match only in parentheses now come before unavailable folders and setups.

### Things you should know

A new sandbox or container shows folder choices as disabled. Clicking one does nothing. Enter explains why you can't use
it. If Farhelm can't read the folders, it still explains the failure and suggests typing a path only when you can change
the folder.

A whole recent setup can replace the new environment with its own destination. In that case the first usable match still
takes priority over agents found only in parentheses. Older, retired container setups keep their place in the list
without taking Enter away from a usable match. Restart with still holds the agent fixed.

### Open questions and possible follow-ups

Typing `farhelm` can still select a past launch in an unrelated folder if the only match is the agent's “(Farhelm)”
suffix. The
[council's seventh recommendation](https://github.com/scode/farhelm/blob/main/product-council/decisions/2026-12-26-launcher-finds-agents-and-models-review.md#decision)
would put the agent first in that case. This plan kept the existing matches and gave usable setups priority. Changing
what counts as a match for that priority is a separate decision.

### PRs

- [#7081](https://github.com/scode/farhelm/pull/7081/changes) ranks launcher choices and explains unavailable folders.

### Checks run, reused and skipped

- On Linux, ran `cargo nextest run --locked -p farhelm-gui --lib` filtered to `launcher::`. An early build failed on a
  partial snapshot during integration (`--no-run`, no recorder ID). The integrated build succeeded.
  `new_environments_disable_folder_results_wide_and_narrow` failed and reproduced alone
  (`279a2c79-db92-48d6-b5e0-cf908bc806bd`, `11c71a0c-bacb-4233-9711-2b0214e9147c`). Initializing both layouts in one
  test app registered Enter twice. After isolating each case, the focused test passed
  (`7e6033ce-7c95-4a40-8197-9547d6f5843e`) and all 1,047 launcher tests passed at `9e65f03a`
  (`217c35e6-5d35-4f4a-9f91-fa2496ecb3cf`).
- Spec, agent instruction, changelog, Rust and Markdown formatting and test delay checks passed. The spec checker
  reported 371 existing warnings. Rechecked the spec and Markdown after clarifying the summary. Reused the other checks
  from `9e65f03a` because only that summary changed. Skipped unrelated suites and screenshot checks because the
  interaction is confined to launcher search and no reference scene shows the affected states.

### Review gate

The independent code review led to a shared check for retired setups and more keyboard and pointer coverage. The
whole-plan spec review found that the summary should specify the first usable setup in the existing order. I corrected
it locally and verified it against the approved detail, code and tests. The wording review found no issues.
