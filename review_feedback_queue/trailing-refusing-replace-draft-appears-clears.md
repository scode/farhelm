# Refusing Replace after a draft appears clears a slow session Delete warning even though Replace never started

Reviewed commit: 1c09beda5c7eedbb01c6675a2bd1525471982762

## TLDR

If new draft or recovery text prevents a confirmed Replace, the session stops warning that a previous Delete may still
remove it.

## Details

Review environment-5/l2 at 1c09beda5c7eedbb01c6675a2bd1525471982762 introduced the unsent Replace path.
d4c66c2ea7efafc078eec27413574674aba2314a extended it to the recovery-text case below. Attribution corrected by blame and
inspection of b771b1db48b856dcf9b9157ad14f476981d69842, which introduced the notice but whose Replace confirmation sent
directly.

Source analysis only. Under crates/gui/farhelm-gui/src, session_list/replace.rs:392-396 calls source_changed and returns
before send when drafts.rs:1101-1104 detects a newly at-risk draft. session_list/replace_yolo.rs:366-379 calls
operations.note on the same session key, overwriting the earlier neutral line via operations.rs:1765-1779. R-1CJK0 keeps
it until another action starts, removal, environment deletion or reset. Compare session_list/lifecycle_tests.rs:590-623
with the host-change refusal coverage in environment_delete_tests.rs. Additional source evidence for reachability:
direct_agent/view.rs:4109 retains queued prompts. A pushed transition from running to Interrupted while the question is
open makes that same queue newly count as lost text (drafts.rs:901-903,914-921,1026-1060). No typing into a modal or
second operation is required. Check that transition between replace.rs:382 and :393 after environment_delete.rs:341-358
has left a neutral notice. Use operations.skipped (operations.rs:1562) for the unsent refusal.

Suggested bucket: other, lost status without a change to consent or dispatch. Confidence: confirmed by source, no
runtime observation.

Possible coverage: cross-group interaction with #6955 and #7028
