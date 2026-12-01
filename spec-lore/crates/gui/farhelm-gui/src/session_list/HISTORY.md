# History: crates/gui/farhelm-gui/src/session_list

Read before changing or removing a cited rule; nothing here is a current rule.

## Rows

- 2026-11-14 (R-WA74T): measured on the test Mac: with every row built, 200 rows idled at about 12% of a core, against
  about 2% for five; the list was virtualized after this; source: I0086.1

## Checkout trash

- 2026-11-15 (R-63DS4): decided by the other-dialogs area's coordinator and recorded in
  `crates/gui/farhelm-gui/src/trash.rs`: no recheck after any failed trash read; source: I0423.2
- 2026-11-15 (R-RN38S): decided and recorded at `TrashButton::deleted`: a trash delete the helm answers with a host
  timeout (504) is followed by no read; source: I0424.7
