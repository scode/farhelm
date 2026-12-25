### What this was about

The Mac app refused to open in two cases where it could have opened: when one check of its background service failed
while that service was still starting, and, on every launch, when another Farhelm had taken this computer over. In the
second case the way back, Take over, was inside the window that never opened. When the app could not open, or had to
close, its message often blamed the wrong thing or gave no reason. Three neighboring problems came with it. When the app
had been opened from inside a session on a Mac, stopping that session could stop or freeze the background service that
manages every session. The app did not show some license notices. And sessions on a Mac could show question marks for
names with accents or Japanese in them. On 2026-12-24 you decided to fix all eight findings. This plan does that.
("Background service" below means the supervisor, the part of Farhelm that runs your sessions; "the helm" is the part
inside the app that the window talks to.)

### Things you should know

**Opening the app**

- When the background service that the app just started is slow, or one check of it fails, the app keeps checking until
  its usual wait is over. One failed check no longer ends the launch.
- When another Farhelm manages this computer, the app opens, and Hosts shows this computer with Take over. It takes
  nothing over by itself.
- When a background service with an incompatible version is still running and the app has no record of having started
  it, the message no longer claims that you started it. It says how to end it either way, including a reboot, which also
  ends the programs running in your sessions.
- When the background service exits during startup, the message gives the error it wrote and names the log file. After a
  crash or a kill there is no such error, and the message only names the log.

**When Farhelm stops while the app is open**

- The alert now says that Farhelm stopped unexpectedly, that your sessions keep running, and to open it again. It used
  to say that Farhelm cannot start.

**Stopping a session the app was opened from**

- On a Mac, stopping, restarting or deleting that session leaves the service that manages it running, also while the app
  is open. The app itself still ends with the session. On Linux the service ends too, as you accepted.
- The detailed rule for this (R-SRER9) has one clause more than the sentence you approved. A process below the service
  still counts as the session's when it carries the session's markers, or when it descends from the session's own
  processes "without the supervisor in between". Without that clause, the sentence contradicted the rule's approved
  summary. The behavior is the one you approved.

**Language on a Mac**

- A session gets `LANG=en_US.UTF-8` when nothing has set a language. That is US English whatever the Mac itself is set
  to. Your shell's startup files can choose another, except those that set a language only when none is set: they now
  find this one and leave it.
- You asked for a check on a Mac first. The project's test Mac was offline, so this plan stopped with a question for
  you. The landing monitor then ran the check itself and answered on your behalf: build the fix, and keep `en_US.UTF-8`
  for every Mac, also after what the check found on macOS 26 (next point). You can still decide differently. That would
  be a follow-up.
- The check ran without Farhelm, on two of GitHub's hosted Macs (macOS 15.8.3 and 26.7.3). A background job and an app
  opened with macOS's `open` command both started without a language, and `ls` showed question marks until one was set.
  That confirms the cause for the app. For a Mac set up over SSH it is only likely: the test job ran as part of a
  logged-in desktop, where Farhelm's service on such a Mac does not run, and that other place could not be reached.
- On the macOS 26 machine, the system's own zsh startup file already set `C.UTF-8` when no language was set. zsh
  sessions on such a Mac change to `en_US.UTF-8`, which can change how names are sorted and dates are written. I can't
  say whether Apple ships that file like this or GitHub changed it. On the macOS 15 machine nothing set a language.
- A session that is already running keeps its environment until you restart it, but new tabs opened in it get the
  language.

**License notices**

- The Open-Source Notices window and `farhelm-desktop --licenses` now show the notices of the OpenCode, OMP and Muse
  marks. The Pi mark is left out, as the plan decided, because its press kit offers it for reuse; the Pi project itself
  is under the MIT License. Goose's mark is under Apache 2.0, whose text the window already shows.

**Size**

- You set a limit of about 100 changed lines for opening the app while another Farhelm manages the computer. That change
  has 103. I counted that as within "about 100".

### Open questions and possible follow-ups

- **None of this has been tried in the app on a Mac.** Worth trying once: open the app from inside a session, stop that
  session and see that the others can still be managed; and run `locale` in a session of an app opened from the Dock,
  and on a Mac set up over SSH. It is left over because the project's test Mac was offline and agents may use no other.

The next two existed before this plan.

- **A computer you set up over SSH that later gets the app.** If the service from that setup is incompatible with the
  app, the advice to reboot does not always end it: on Linux that service starts again by itself after a reboot. On a
  Mac, Farhelm expects that you have to start it again, but nobody has verified that. I left it out because it needs its
  own message or remedy, which the plan did not decide.
- **Adding this same computer over SSH and choosing Take over there.** By reading the code, that turns the app's own
  entry for this computer into a duplicate, and the next launch waits 30 seconds and refuses. Not reproduced. It is left
  over because it needs a decision on which entry wins.

### The PRs

- #6419: the message about a background service the app has no record of, and the alert when Farhelm stops.
- #6421: the app keeps checking a service that is slow to start.
- #6423: the reason why the service exited.
- #6425: the app opens while another Farhelm manages this computer.
- #6427: on a Mac, stopping the session the app was opened from leaves the service that manages it running. It also
  corrects a note for the docs writer that #6425 made untrue, to keep that change within your size limit.
- #6428: license notices of the agent marks.
- #6454: a UTF-8 language for sessions on a Mac.

### Checks

Run now, on this Linux machine, with the stack rebased onto the `main` of 2026-12-25:

- `cargo nextest run -p farhelm-desktop`: 198 of 198 passed; run `2a26b398-c40b-44d7-b4c4-5feae82ea5a3`.
- `cargo nextest run -p farhelm-supervisor --lib`, limited to starting sessions, their tabs and environment, and ending
  their processes: 495 of 495 passed; run `1a6761a9-5c98-4898-b462-bbe08bf6c9d7`.
- `cargo nextest run -p farhelm --test supervisor_tether --test e2e`, limited to how a failed supervisor prints its
  error, new sessions, and stopping and deleting them: 51 of 51 passed; run `1c0da035-6529-460e-bf53-56eeec21776e`.
- After these runs only code comments, a changelog draft, a note for the docs writer, the list of rules shown to someone
  who edits the app's code, and PR numbers in the triage archive changed.
- Clippy for the desktop app, the helm, the supervisor and the `farhelm` command, tests included: clean. Formatting, the
  test sleep check and the changelog format check: clean. The spec tree check: no errors.

Skipped, with the reason:

- Anything on a Mac: none is available to this executor. The language default is tested on Linux with the platform
  passed in as a parameter. For stopping a session, a Linux test checks that the search for a session's processes passes
  over the service itself. No test stops a session that the app was opened from.
- Reference pictures of the app: no window or dialog in them changed. The notices window only shows more text.
- The other unit and end-to-end tests: many of them start or stop sessions and so pass through the changed code, but on
  Linux the only difference there is that a cleanup leaves out the service itself. I judged the selected tests enough to
  cover that.

### Reviews

- **Code review** (Opus, high effort), once per PR, and once more for the reworded messages. It found no bug that is
  still open. What it reported was fixed or is recorded above, except one suggestion that was declined: tying the title
  of the alert that Farhelm stopped to its text in code, which would have needed a new type only for a test.
- **Spec-compliance review.** Each of the first six PRs was reviewed on its own before the plan stopped for the Mac
  check, and corrected where needed. After the rebase, the language fix was reviewed clean, and then the whole stack.
  That review asked for one correction, in the list of rules that someone who edits the app's code is shown. The
  correction was verified in a second, limited review, which was clean. Nothing needed a decision from you.
- **User-facing text review** (Gemini 4 Neon, high). It could not run on the executor's machine, so the landing monitor
  ran it for the first six PRs. I took all three findings: "reboot" instead of "restart this computer" and "open Farhelm
  again" in the message about the unrecorded service; plain words for how the helm ended in the alert; and one readable
  sentence for the reason the service exited. In the last one I drop the numbers in front of causes only where they
  really number a list, so an error that itself starts with a number stays whole. The language fix adds no text to the
  app, so nothing was left to review.
- **One rule the plan did not list** (R-99TQH): how a failed `farhelm supervisor run` prints its error. The app now
  reads that output, so its form had to be written down.
