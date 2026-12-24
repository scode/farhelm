+++
summary = "Developer and test tooling: test-run recording, workers, GUI and docs-media tooling, plans tooling, devbuild."
wire_depends = ["crates/farhelm"]

[[owns]]
path = "docs/test-run-evidence.md"
tag = "permanent"
reason = "documents the test-run recorder and its evidence format"

[[owns]]
path = "docs/test-sleep-check.md"
tag = "permanent"
reason = "documents check-test-sleeps.py and its isolated interpreter"
+++

# Scripts: developer and test tooling

The repository's developer and test tooling: the test-run recorder, workers, GUI and docs-media tooling, plans tooling
and devbuild. Its consumers are the people and agents who run it, and the flows in the instruction files say how; the
rules for changing it are in this module's `INTERNALS.md`.

## Summary

No rules yet.
