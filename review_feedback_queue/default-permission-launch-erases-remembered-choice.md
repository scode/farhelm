# Launching one agent makes the launcher forget the permission chosen for another

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The launcher preselects the permission mode the user last chose. That memory is shared by all agents and is erased by
launches that have nothing to do with it. Someone who always runs Claude in YOLO mode starts one Pi session. The next
time they open New for Claude, Guarded is selected again, and they must notice and change it.

It also happens in the less safe direction. A user who chose Approve for Goose starts one Codex session with its default
Guarded mode. The next New launch for Goose starts from Goose's default, YOLO, and no warning mentions that the earlier
choice is gone.

## Details

Bucket: `other`. The selected mode is visible in the form, and hosts with the default setting still ask before a YOLO
launch. The Goose case is an argument for `high`, because a safer choice is dropped silently.

`crates/farhelm-helm/src/store.rs:236-240` and the write at about 305-318 keep one permission for all agents and set it
to nothing when the launched mode equals that agent's default. Pi and OpenCode offer only YOLO, so YOLO is their default
(`crates/farhelm-proto/src/launch.rs:623-640` and 827-871), and every launch of them clears the memory. A new draft then
falls back to each agent's own default (`crates/gui/farhelm-gui/src/launcher/draft.rs:1585`). The red banner compares
modes within an open draft and so does not appear.

The test `only_an_explicit_selection_shapes_history_and_remembered_defaults` pins the clearing.

Verify: in a store test, record a Claude YOLO launch, then a Pi launch, and read the remembered permission.

Fix: remember the permission per agent, as wrapper prefixes are remembered. A smaller fix is to leave the memory alone
when the launched agent offers only one mode, or when the user did not touch the permission.

Possible cover: R-RMC2Y says that such a launch clears the memory "instead of preselecting YOLO for another harness".
That explains why YOLO is not stored. It does not explain why an earlier deliberate choice is erased, since leaving it
alone would satisfy the reason too. The triage decision on `custom-permission-clears-default-untested.md` in
`TRIAGE_OUTCOMES_ARCHIVE.md` confirmed the clearing for Custom, which is not part of this item.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
