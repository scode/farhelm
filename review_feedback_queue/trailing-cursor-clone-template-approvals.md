# Save as template drops a cloned Cursor session’s Custom approvals

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

A template saved from a cloned Cursor session can omit its Custom approval flags.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### Save as template drops a cloned Cursor session’s Custom approvals

Reviewer `picker/p5`, log line 31, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/gui/farhelm-gui/src/templates/fields.rs:200-223`

Clone restores a Cursor agent’s explicit permission and flag words (launcher/draft.rs:653-655,665-693,
crates/farhelm-proto/src/launch.rs:762-765). For ordinary hosts launcher/view/save.rs:38-65,164-188 still opens Save as
template. templates/apply.rs:107-125 snapshots Custom and its words. The changed editor add-menu predicate excludes
every approval field while Cursor is selected, and templates/save.rs:79-88 reuses that predicate to remove approvals
from the save candidate. Field::remove at fields.rs:174-177 clears the flags too. The checklist at save_panel.rs:364-367
thus lacks the choice even if the user unchecks Agent type to save a partial template. Switching agents first clears the
flags (launcher/draft.rs:877-881). Separate eligibility to add a new row from retaining an existing explicit Custom
choice for the checklist, and keep the refusal while Agent type names Cursor.

Check a Clone with Custom words, uncheck Agent type and inspect the partial template. Before this change, parent
templates/fields.rs:199-220 did not exclude Cursor, which allowed Custom at parent
crates/farhelm-proto/src/launch.rs:723-726. With the agent omitted, fields.rs:389-401 offers all permissions and
crates/farhelm-proto/src/launcher.rs:656-659 validates the corresponding flags independently of agent. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61, corroborated by retire/r9. Parent c3b1e7ee64164d7b5623c8398a287f16d0028aae
crates/farhelm-helm/src/launches.rs:472-476,493-495,627-638,660-666 preserves explicit Custom choices.

At tip templates/save.rs:131-144 selects from the already filtered candidate.
crates/farhelm-helm/src/templates.rs:98-123 and store.rs:6321-6338,6293-6308 would accept and preserve the valid
agent-less pair, and crates/farhelm-proto/src/launcher.rs:1153-1164 applies it to a compatible agent. Unchecking a
template field is distinct from an actual change of agent under CONTRACT/launch-agent-options.md:296-301 R-P2C21.

**tldr** — When saving a template from a cloned Cursor session, the checklist omits the session’s Custom approval flags.
You have to re-enter them to reuse them without Cursor.

**bucket** — other

**confidence** — confirmed

**possible cover** — Same issue as retire/r9, corroboration only. No separate report for r9. No queue search.

**proposed drop** — false

**basis** — CONTRACT/templates.md:247-256 R-VB8K5 ‘Permissions and a wrapper prefix are checked only after an explicit
choice’ and crates/gui/farhelm-gui/src/templates/save_tests.rs:262-275 ‘a Clone checks agent type, model, effort,
permissions and wrapper prefix’. CONTRACT/harness-cursor.md R-WQSFF allows reuse once the agent choice is removed.
R-0ZDVS saves checked fields only. crates/gui/farhelm-gui/src/templates/INTERNALS.md:515-525 R-GESSP separates explicit
choices from remembered defaults and names the Clone test. CONTRACT/templates.md:239-256 R-MRGZF ‘The checklist captures
the current tab’s choices’ and :165-168 R-RP52A ‘permissions (including Custom and its words together)’.

**caveats** — Source only. The checklist shows the omission, the source is unchanged and no automatic launch or bypass
of permission checks is established.

### Picker p5 confirmed at the compiler and template storage boundary

Reviewer `retire/r9`, log line 23, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/gui/farhelm-gui/src/templates/fields.rs:200-223; crates/gui/farhelm-gui/src/templates/save.rs:79-88`

TLDR: A cloned Cursor agent can carry Custom approval words. Save as template omits them even when the user removes
Agent type to save a partial template.

Details: parent c3b1e7ee64164d7b5623c8398a287f16d0028aae crates/farhelm-proto/src/launch.rs:723-726 offered Cursor
Custom. crates/farhelm-helm/src/launches.rs:472-476,493-495,627-638,660-666 kept explicit permissions and compiled the
words into the saved launch.

At tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61 launch.rs:762-765 still recognizes the value. The save checklist loses
it at fields.rs:174-177,200-223 and save.rs:79-88 before selection at :131-144. Helm templates.rs:98-123 validates then
stores, proto launcher.rs:598-603,656-659 only refuses a retired agent if present and checks the pair. Helm
store.rs:6321-38,6293-6308 round-trips all fields in JSON. Proto launcher.rs:1153-1164 applies paired words to a chosen
compatible agent. Separate offering a new field from retaining the explicit pair until the user decides which fields to
include. Verify the agent-less save, and refusal with Cursor retained.

Bucket other.

Confidence confirmed by source only. Caveats: no change to original session or automatic approval bypass.

R-P2C21 CONTRACT/launch-agent-options.md:296-301 requires clearing on an actual change of agent. Unchecking a template
field does not change the launcher agent.

possible_cover: same issue as picker/p5, corroboration for that record only. proposed_drop: no. Basis:
CONTRACT/templates.md:239-256 R-MRGZF “The checklist captures the current tab’s choices” and R-VB8K5, R-WQSFF
CONTRACT/harness-cursor.md:14-17 “until the choice is changed or removed”. Synthesis clarification for picker/p5:
crates/gui/farhelm-gui/src/launcher/draft.rs:653-655,665-695 restores the original as explicit using proto
launch.rs:592-599,762-765. templates/apply.rs:107-125 preserves valid flag words in the snapshot.

R-RP52A CONTRACT/templates.md:165-168 explicitly lists “permissions (including Custom and its words together)” and
R-XTVNJ crates/farhelm-proto/src/launch/CONTRACT.md:327-333 requires explicit pairing.

Check an otherwise empty Agent template with Custom and its valid words against a compatible Agent tab. Helm
launches.rs:1226-1253,1305-1315,613-624 still validates a supported harness and compiles the words, and
yolo_guard.rs:123-130 requires non-YOLO for agent vouching. The app shows the omission, so this is a checklist defect
only, distinct from agents/l5. No separate queue item beyond picker/p5.

## Triage note (Grok (old))

The `grok-build` plan (#5306) routed retired Grok (old) sessions and templates through the same retired-agent handling
as Cursor. During triage, check whether this finding applies to Grok (old) as well and widen the outcome if so.
