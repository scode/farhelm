# Repairing a template’s agent preserves the previous agent’s Custom flags

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

A saved template can carry one agent’s Custom permission flags into another agent’s command.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `picker/p15`, log line 57, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/gui/farhelm-gui/src/templates/editor/rows.rs:439-445`

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61, templates/editor/rows.rs:439-445 changes only agent and registration. The
saved Custom mode and words at :600-648 remain. templates/fields.rs:301-310 accepts them if the replacement offers
Custom (crates/farhelm-proto/src/launch.rs:754-765, e.g. Codex). templates/editor.rs:728-745,764-781 saves the draft
whole. crates/farhelm-proto/src/launcher.rs:1153-1164 applies the explicit pair after the new agent. By contrast the
launcher clears previous words on switch at launcher/draft.rs:874-883. The changed templates/editor_tests.rs:653-689
checks rejection with Goose only.

Check a supported-to-supported Custom transition including Cursor repair. Require explicit re-selection of the mode and
words on agent change, or clarify that the rule is limited to the launcher if template edits should intentionally keep
the old pair. templates/editor.rs:477-489 only syncs inputs after the change. templates/fields.rs:471-475,491-504
validates the explicit pair and clones the fields intact. crates/farhelm-helm/src/launches.rs:613-624,1244-1253 then
compiles those words for the new agent. The ordinary launcher correctly clears them in the separate reconcile path
covered by crates/farhelm-proto/src/launcher.rs:1696-1716. A current same-version Claude-to-Codex template also
exercises the editor path. The issue does not rely on unsupported Cursor admission. The changed
crates/gui/farhelm-gui/src/launcher/request_tests.rs:445-446 explicitly calls out the risk of silently changing the
user's choice. Lines 494-507 check that switching Cursor to Codex drops Custom words in Replace with. The template
editor keeps the Custom controls with the new agent label at templates/editor/rows.rs:634-655 and synchronizes the old
words at templates/editor.rs:619-624,686-710.

**tldr** — Changing a saved template from Cursor to another agent that supports Custom approvals can pass Cursor’s
approval flags to the new agent without asking you to reselect them.

**basis** — CONTRACT/launch-agent-options.md:296-303 R-P2C21 ‘Changing agent type clears Custom and its words, even when
the new agent type also offers Custom’ because ‘the words belong to the previous agent type’s command line.’
CONTRACT/templates.md:76,345-349 R-BKGDB requires retaining incompatible fields and refusing Save. It does not
explicitly permit a cross-agent transfer of Custom flags. Original spec-lore/frozen/SPEC_impl.md:5583-5585 ‘A harness
switch drops both even when the destination also offers Custom, because words belong to the source CLI.’ R-72V1B at
crates/gui/farhelm-gui/src/templates/INTERNALS.md:544-549 preserves incompatible fields for review but does not address
Custom-to-Custom transfer.

**confidence** — confirmed

**bucket** — other

**possible cover** — Potential scope ambiguity of R-P2C21. Pre-existing editor behavior newly relevant to Cursor repair,
distinct from p5 which concerns unchecking agent type to create a partial template. No coverage search.

**proposed drop** — false

**caveats** — Source only. Confirmed transfer of existing flags and literal mismatch with the unqualified rule. If the
intended scope is only a switch in a launch draft, clarify the contract. User-visible fields, explicit Save and later
template use required. No established bypass or demonstrated loss. Custom still counts as YOLO per R-RRFDG.
