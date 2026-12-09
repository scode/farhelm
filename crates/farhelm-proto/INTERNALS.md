# The helm-supervisor protocol: internals

Rules for changing the protocol crate that no consumer observes directly. The rules every protocol change follows (when
a change is additive and when it needs a bump) are in the CONTRACT, because both ends rely on them.

## Summary

- R-MA1F7: `terminal_missing` required a protocol bump, because a peer ignoring a positive report would make the app
  keep trying to attach.

## Rules

### R-MA1F7: `terminal_missing` is not a tolerated additive field

Ignoring a positive report would cause the app to keep trying to attach, so the field is load-bearing in the sense of
R-BHMV9 and needs a protocol bump, never a same-version addition.

enforced_by: review
