# History: crates/farhelm-desktop

Read before changing or removing a cited rule; nothing here is a current rule.

## The desktop binary

- 2026-12-24 (R-WDP2K): the maintainer chose to keep dictated speech, saved privately on the user's computer, until it
  is delivered or discarded (R-3J7J9). Keeping it in a folder in the app's state directory, without a lock, is the
  planner's design. Source: triage outcome `lost-microphone-discards-dictation.md`, executed by the
  `keep-dictated-speech` plan.

- 2026-12-19 (R-H3HCV): the maintainer confirmed that a login PATH refusal should show the shell path, exit status, OS
  spawn error when applicable and a bounded, escaped single-line excerpt of stderr (redaction-audit plan, decision 5).

- 2026-12-19 (R-GNYSX): the landing monitor chose to drain and discard stderr after setting PATH on the maintainer's
  behalf when answering the redaction-audit landing block. This was not a maintainer confirmation. A background job
  could grow a private temporary file without limit even after unlink (R-CH45P). Closing the reader when the shell exits
  can kill the job on its next write.

- 2026-12-19 (R-0Q0JE, R-4XSVF, R-GX2M8, R-R41H3, R-359X4, R-H3HCV, R-PH6ZJ): the maintainer confirmed a 30-second limit
  on macOS and Linux and an actionable startup refusal on lookup failure. Earlier builds kept the inherited PATH on
  lookup failure or a five-second timeout. Tools outside it stayed unavailable for that run. The old app-wide notice
  recorded neither the PATH nor the failure cause, so a retained row cannot establish a timeout.

- undated (R-9ET1B): until the GPUI app was wired in, the `farhelm-desktop` binary ran the bootstrap without a window;
  at the spec split it opens the GUI window (`crates/farhelm-desktop/src/lib.rs` calls `farhelm_gui::bootstrap::run`);
  source: I0030.4.
- undated (R-9ZXFW): the payload directory, the ensure-hosts file and the devbuild flag were once set by flags of
  command-line commands that have since been removed; they live on as `HelmArgs` fields the desktop app fills in;
  source: I0704.3.

## The local supervisor

- 2026-12-26 (R-93MYF) The maintainer adopted item 3 of
  `product-council/decisions/2026-12-26-app-starts-and-explains-review.md`, "Decision". Recovery advice must work
  without rebooting. Rebooting ends running sessions and may bring back the incompatible service. The
  `startup-duplicate-and-version-recovery` plan chose the platform-specific steps and kept the refusal before the window
  opens. The accepted gap when a crash leaves a supervisor without a record remains.

- undated (R-XQ8JT, R-SKQ6W, R-M2ZZ2): bug: a successor supervisor started while the old one's threads were still
  exiting (its main thread already read as a zombie) came up read-only and never served; this is why a stopped
  supervisor counts as gone only once every thread has finished; source: I0746.9.
- undated (R-MPHND): the app once passed `--exit-on-stdin-close` to the supervisor it started; source: I0745.3.

## The saved window frame

- undated (R-TFCB6, R-YG515, R-19MF7, R-345Y1, R-CXWY8, R-BPZK4, R-3P5K0, R-6M63Z, R-M9CM3, R-DQP79, R-K703W, R-R7VWC,
  R-RHD38, R-YS429): the old Dioxus/Tao app stored the window frame in physical pixels (record version 2) and saved
  global positions; the GPUI app's record (version 3) is in logical pixels; source: I0725.3.
- undated (R-CXWY8): checking the fit against the displays' full bounds rather than their work areas kept what the old
  app did; source: I0725.6.
- 2026-12-29 (R-19MF7, R-TFCB6, R-CXWY8, R-R7VWC): plan `mac-second-display-restore` added an optional display UUID to
  version 3 so a Mac window can return to its own display. Losing a display or position used to shrink a window even
  when its size fit. The app now centers that size.
- undated (R-19MF7): the old app, which saved global positions, put a window back on the secondary display it was last
  moved to; reopening on the primary display is a regression from it; source: I0725.8.
- undated (R-345Y1): the old app wrote the frame once, when the window closed; GPUI's 200 ms quit budget ruled that out,
  so the frame is written once the window settles; source: I0725.14.
