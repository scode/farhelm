# Launcher recents: internals

Rules for changing recent setup rows and applying remembered choices.

## Summary

**Recent setups**

- R-2J498: Recent setups group a complete selection by canonical destination and effective permission, so an omitted
  YOLO default and an explicit YOLO row are one setup.
- R-WJ053: Legacy launch rows without a canonical destination keep their own spelling as a distinct group.
- R-Z9J65: Recent setups sort by frequency, descending, the newest retained occurrence breaking ties. Only the strip
  puts usable setups ahead of retired and missing-target setups before limiting the result to three. Preserve order
  within each group.
- R-RSGN2: An omitted model or effort is part of a selection's identity, not a wildcard that merges explicit choices.

## Rules

### R-2J498: How recent setups group

Ordinary recents and search-result recents use the same grouping.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/recents_tests.rs::an_omitted_default_and_its_explicit_value_are_one_setup,
test:crates/gui/farhelm-gui/src/launcher/recents_tests.rs::aliases_group_by_canonical_folder

### R-WJ053: Legacy rows stay apart

No mutable folder projection is consulted and no aliases are guessed.

enforced_by: review

### R-Z9J65: Recent setup order

Before limiting the strip to three rows, move retired setups and those missing a recipe or container host behind usable
setups. Preserve frequency and recency order within each group. Search retains the full ranking.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/recents_tests.rs::frequency_then_recency_and_three_at_most,
test:crates/gui/farhelm-gui/src/launcher/recents_tests.rs::unavailable_setups_move_back_before_truncation

### R-RSGN2: Omitted model or effort is identity

An omitted model or effort stands for the saved harness default.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/recents_tests.rs::default_and_explicit_models_and_two_folders_stay_apart
