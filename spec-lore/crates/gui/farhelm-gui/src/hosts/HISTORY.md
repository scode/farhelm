# History: crates/gui/farhelm-gui/src/hosts

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-12-08 (R-D7QG0): decided that the red host identity token keeps its own shade, distinct from the danger color in
  both themes, settling the open question between I0914.3 (the same value as `--danger`) and the code's distinct values;
  source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-18 (R-VJ0D4): the maintainer decided that the checkout folder, like credentials, gets Discard and Save in the
  dialog's pinned footer and is asked about on close like credentials (still Keep editing and Discard, with no Save),
  which closes the known gap where closing the dialog dropped an unsaved folder draft without asking; source: maintainer
  decision 2026-12-18 on the planning questions page of `redesign-host-settings-dialog`
