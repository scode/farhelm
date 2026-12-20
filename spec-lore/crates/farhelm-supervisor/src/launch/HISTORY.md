# History: crates/farhelm-supervisor/src/launch

Read before changing or removing a cited rule; nothing here is a current rule.

## Screens of dead terminals

- undated (R-3K83N): older builds captured screen frames before stopping a process and stored them under
  `<state>/snapshots/`; that stop-time snapshot store was removed because the product forbids painting a frame with no
  process behind it (R-8W4RD, R-YHMHC); the code's test doc calls it "the removed stop-time snapshot store"; source:
  I0266.4

## Launch error classification

- 2026-12-19 (R-JNRYZ, R-FXQYA): the maintainer confirmed that an unanswered home probe should report its exit status
  and bounded stderr, and an unreadable credential snapshot its OS error. Probe stdout and malformed credential contents
  stay private.

- undated (R-HWJTJ): rejected alternative: a sentinel written by the shell after a failed `exec` was audited and
  rejected. Interactive bash survives a failed exec, but zsh terminates on it in every mode, so shell-side code after
  `exec` never runs for zsh users; the shim works identically under any `$SHELL`. Kept so the design is not proposed
  again; source: I0266.12

## BROWSER forwarding

- 2026-12-19 (R-RRG5H): Farhelm's own executable path falls under R-BN9KY. Logging it escaped with the offending
  character or constraint lets the operator see why BROWSER was omitted.

- undated (R-RRG5H, R-B3YMF): inspection of Claude Code 2.1.296's Linux bundle found that its native opener passes
  BROWSER as one executable to an argv-based child helper, not as a template, so automatic forwarding does not work
  there; the explicit Farhelm verb (`farhelm agent open-url`) remains usable. This is a vendor version observation and
  will age; source: I0903.3
