# Settings notifications: internals

Rules for changing the ntfy alerts and Blocked agents form lifecycle.

## Summary

- R-82HQS: Closing Settings waits for an outstanding ntfy save or test; one that outlives the dialog is not retracted,
  and component state updates only while mounted.

## Rules

### R-82HQS: Closing waits for an ntfy save or test

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::a_close_waits_for_a_test_on_a_clean_ntfy_form, review
