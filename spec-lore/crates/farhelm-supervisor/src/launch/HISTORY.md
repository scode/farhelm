# History: crates/farhelm-supervisor/src/launch

Read before changing or removing a cited rule; nothing here is a current rule.

## Starting a different agent

- 2027-01-01 (R-SSCZG, R-1C96D) An in-place Replace can supply a first message like Create and name a conversation like
  Restart with. Neither input belongs to a future run. Publication supersedes earlier Codex profiles even when the
  replacement uses no profile itself.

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

## The home probe

- 2026-12-24 (R-JNRYZ): a probe that exited without an answer was the one that kept its process group, so a helper that
  a wrapper had started in the background ran on after the failed launch. The rule promised the kill only at the
  deadline, past the output limit and after an answer. Asked whether to close the remaining gaps where something is left
  running, the maintainer chose "Close them all"; the rule now names this case too. The same change says that the probe
  is not given the terminal (R-ERPMS). Source: triage outcomes `trailing-bounded-cmd-ended-skips-kill-group.md` and
  `codex-wrapper-prompt-blocks-launch.md`, plan `agents-start-behind-wrappers`.

- 2026-12-25 (R-JNRYZ): the rule names one exception to "nothing in its process group outlives the probe": a process of
  another user, such as a `sudo` that waits for a password. The kernel refuses Farhelm's signal there, and the shim
  waited for that process without a limit, so the launch hung and never showed the refusal. It now waits 2 seconds. The
  exception follows from R-VWAAM, which already says that Farhelm may not be able to end such a process.
