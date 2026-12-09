+++
kind = "harness"
scope = "Pi: model and thinking levels, typed locator reporting, child Pi may replace or withdraw the resume target, trust switch"
+++

# Pi

Pi's launch choices, its workspace trust, and the Pi-specific rules of conversation tracking. Pi's model choice is
shared with Goose and OMP (R-4DPD7, in the harness-goose part); its trust switch is one of three (R-83YSA, in the
harness-codex part).

## Summary

**Launch choices**

- R-4BWJH: Pi offers seven thinking levels (`off` through `max`) and only the visibly labelled YOLO mode, stored as
  `yolo`.
- R-CP8PB: An older stored Pi snapshot without the formerly optional permission field reads and displays as YOLO.

**Workspace trust**

- R-0KRD4: Pi has a trust switch but no hint band and no trust-question recognizer: its project-resource approval
  (`--approve`) is not recognized as a trust question.

**Conversation tracking**

- R-ATR1C: A Pi report without a session file withdraws the old resume target; before a resume the exact file's first
  record must match, or the offer is withdrawn and the stale request refused, never launched fresh.
- R-8C92G: A child Pi that loads Farhelm's reporter (passed on by a third-party extension, say) can replace or withdraw
  the session's Resume target (accepted).

## Rules

### R-4BWJH: Pi thinking and its one mode

Pi requests `off`, `minimal`, `low`, `medium`, `high`, `xhigh` or `max` thinking. Its only mode is the visibly labelled
YOLO, which describes the absence of Pi's built-in tool gate, not its project-resource `--approve` flag. Pi stores that
mode as `yolo`.

enforced_by: test:crates/farhelm-helm/src/launches.rs::pi_accepts_only_its_yolo_label_without_an_approve_flag,
test:crates/farhelm-helm/src/launches.rs::goose_and_pi_compile_their_native_openrouter_contracts

### R-CP8PB: Older Pi snapshots read as YOLO

This is compatibility for stored launches.

enforced_by: test:crates/farhelm-helm/src/launches.rs::pi_accepts_only_its_yolo_label_without_an_approve_flag, review

### R-0KRD4: Pi trust has no hint band

Pi uses its project-resource approval flag (`--approve`) for trust only.

Accepted gap: there is no discovery hint for Pi.

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::pi_and_command_launches_borrow_no_band,
review

### R-ATR1C: Pi's resume target and its check

Before a Pi resume, Farhelm reads the bounded first record of that exact file without following symlinks and requires
its session ID to match. A failed check withdraws the durable resume offer, which makes Restart unavailable, and rejects
the stale Resume request so the user can refresh; it never silently launches fresh under that request.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::pi_report_before_publication_and_missing_file_refresh_the_offer,
review

### R-8C92G: A child Pi can move the Resume target

enforced_by: review
