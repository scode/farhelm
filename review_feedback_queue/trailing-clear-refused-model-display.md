# After /clear a refused model carry can still appear as the active model of the new conversation

Reviewed commit: 4ff332644007c5a6aae2bce3a8c7a25a91097394

## TLDR

A user can read a warning that the agent refused a model change yet see that very model beside the new draft.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-1/l4` at `crates/farhelm-supervisor/src/direct_agent/acp.rs:3285`.

Commit `4ff332644007c5a6aae2bce3a8c7a25a91097394` (R-QHC43 explicit current-report requirement, existing driver
behavior).

For a non-Guarded run with a model and no effort, trace /clear with an opening answer omitting configOptions and a
failed carry RPC. crates/farhelm-supervisor/src/direct_agent/acp.rs:3265-3303,2708-2720 retains old config_options,
publishes them and schedules a carry as unknown. Lines 3903-3911,3929-3949 warn without retiring that current value.
runtime.rs:2382 hands the view metadata to snapshots. crates/gui/farhelm-gui/src/direct_agent/view.rs:9156-9170 and
view/prompt_strip.rs:647-655 show it without any knowledge of the failure, contrary to
CONTRACT/direct-agents.md:925-929. Separate cached choices for retry from confirmed current metadata. Verify the
snapshot after a refused carry without any intervening configuration update. Additional source validation: acp.rs:5899
clones the metadata for runtime.rs:2382. If a saved pair existed, acp.rs:3929-3930 sets config_fallback, and 2635-2639
accepts active_choices (1142-1153) from the same stale list for Restart on normal completion. This also defeats the
fallback update to what the agent kept in R-A6JEC.

Suggested bucket: other, uncommon incorrect model display.

Confidence: confirmed by source.

Possible cover: R-A6JEC describes retrying unknown values, not displaying them as confirmed. Related to l3, distinct
cause.

Proposed drop: none
