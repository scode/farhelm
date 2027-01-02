# History: crates/gui/farhelm-gui/src/terminal

Read before changing or removing a cited rule; nothing here is a current rule.

## Protocol faults

- undated (R-MGAHC, R-QN2WF): the old browser app treated a terminal protocol fault as one more transport loss and kept
  probing every 30 s (`streamFailed` in its terminal.js at the reference commit); the GPUI terminal restarts locally and
  stops after a bounded number of faults instead; source: I0080.4
- 2026-12-24 (R-QN2WF): the maintainer accepted that a connection drop doesn't stop the clock that forgets a terminal's
  protocol faults, so time spent disconnected can count as time working well. The code had always done so on purpose,
  but the rule didn't say it. Source: triage outcome `fault-count-forgotten-while-link-down.md`, plan
  `rules-terminal-and-agents`.

## Closed tabs

- undated (R-A84PB): reported as `other`, a NotFound tab attach refusal sent the old browser app's reconnect ladder
  through every attempt for every listed tab, rebuilding a terminal each time; the helm now reports it as `tab_closed`
  and the desktop stops on it; source: I0308.3

## GPUI observations

- undated (R-WNZFC): one report of GPUI's never-evicting glyph atlas (infiniterm#758) saw 286 MB after 18 hours of
  zooming the terminal, which is why text size stays on whole-point steps; source: I0230.1
- undated (R-R92HH): the weak-reference rule for input handlers was found when the terminal got its input handler: a
  view that was its own `ElementInputHandler` outlived its retirement and kept focus on an element nobody drew; source:
  I0206.1

## Link displays

- undated (R-MFT3Y): the old web client shortened the whole destination to 300 units; the GPUI display shows the target
  whole and keeps that shortening only for the quoted label and address; source: I0372.1

## Merged during the migration

- undated (R-2VP7A): the duplicate R-0P8MA (I0369.1, printed web links need no destination panel) merged into R-2VP7A
  during the migration review; source: I0369.1

retired: R-0P8MA

## Decisions

- 2027-01-02 (R-6YTCT, R-1S9PD) The same session and tab can now lead to a different agent. Keep the path for a file
  that reached the host, but only an ordinary upload for the draft that stayed can still add its chip.

- 2026-12-08 (R-KG94Z): decided that a text size step shows at once and is held ahead of the store until the helm
  replies to the latest write, settling the open question between I0054.2 and I0085.3, I0085.4; source: resolved on the
  maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-13 (R-KG94Z): stated in R-KG94Z that a reset forgets an unanswered text size step, as R-TH7YZ says of the
  sidebar's hold. The old implementation spec held the text size "the same way" as the sidebar, reset included, but the
  migration kept the reset clause only for the sidebar, while the app and a test already forgot the text size hold too;
  source: the maintainer's 2026-12-12 triage decision on `trailing-citation-rewrite-misattributions.md`, carried by the
  `docs-and-comment-cleanup` plan.
- 2026-12-22 (R-DVRZ1): the maintainer confirmed (R-SMCM7) that terminals cancel an interrupted click the way a directly
  integrated agent's transcript does (triage question Q2). On the plan's second planning page the same day they accepted
  that pressing another button while dragging over text stops the selection without copying it, where it used to carry
  on and copy, and approved still copying text already selected by a double-click, triple-click or Shift-click; source:
  the triage decision on `trailing-terminal-ignores-non-left-release-and-outside-press.md`, carried by the
  `terminal-non-left-outside-press-cancel` plan.
- 2026-12-22 (R-E8249, R-PZMVY, R-SZ05K): every link display waits for its first presentation, where only one with a
  tunnel hint did before. R-SZ05K's summary also named too little to be followed alone and now carries what a remote
  session's display must show; source: the maintainer's triage decision on outcome
  `trailing-osc8-and-file-disclosure-skip-presentation-wait.md`.
- 2026-12-22 (R-E8249, R-PZMVY, R-SZ05K): only a presentation that shows the display whole ends its wait, and a frame
  that clips or covers it starts the wait again, where any first presentation used to end it for good; source: the
  maintainer's triage decision on outcome `trailing-tunnel-hint-presentation-clears-while-covered.md`.
- 2026-12-22 (R-SZ05K, R-E8249): the known-destination rule covers every link whose parsed host is loopback, where it
  used to cover only links that passed the tunnel URL checks, so the rest opened on this Mac even with Cmd held. A link
  no tunnel can carry stays clickable, and its display says so; source: the maintainer's triage decision on outcome
  `trailing-non-strict-loopback-uri-bypasses-mac-refusal.md`.
- 2026-12-24 (R-DVRZ1): leaving a session whose terminals stay parked drops a held press as hiding the tab does. The
  maintainer had confirmed the interrupted-click rule on 2026-12-22 (R-SMCM7), but it named only the tab, and a shell
  tab of a parked session kept a held link press that then opened the link on return; source: the maintainer's triage
  decision on `trailing-session-switch-keeps-shell-tab-link-press.md`, carried by the `menus-act-on-what-you-chose`
  plan.
- 2026-12-24 (R-DVRZ1): the maintainer approved two additions to the rule they had confirmed on 2026-12-22 (R-SMCM7):
  only the first press of a double- or triple-click can open a link, and a quick Option-click on a link that Farhelm
  acts on no longer types arrow keys into the program as well. The cursor still moves on a path whose file can't be
  downloaded, since otherwise the click would do nothing there; source: triage outcomes
  `double-click-opens-link-twice.md` and `option-click-link-sends-arrow-keys.md`, plan `terminal-links-open-whole`.
- 2026-12-24 (R-6YTCT): a dictated recording's upload no longer leaves an interruption notice, because its holder keeps
  the recording; source: triage outcome `failed-voice-upload-loses-recording.md`, executed by the `keep-dictated-speech`
  plan.
- 2026-12-26 (R-6YTCT): file uploads used to end with their terminal view. See plan `background-file-uploads`.
