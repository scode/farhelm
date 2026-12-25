### What this was about

Farhelm's written rules for hosts, sandboxes, the Mac app and dictation said things the app doesn't do, or contradicted
each other, in 21 places that you triaged. Anyone following such a rule could have "corrected" working behavior, or
built on a promise the app doesn't keep.

On 2026-12-24 you decided that a wrong rule is corrected to what the app does. For six of the findings you also accepted
the behavior itself, to be written down with its reason. This plan did that. Nothing in the app changes: no behavior,
saved data, message or text.

### Things you should know

**What the rules now accept, as you decided**

- If a host's supervisor restarts while a network drive that holds checkouts isn't responding, the whole host may stay
  unreachable until the drive responds, including sessions that don't use the drive. On the computer the app runs on,
  Farhelm itself may not open until then. The reason: both have to happen at the same time, and the host recovers once
  the drive responds.
- Update of a host where nothing answers acts on whatever machine the host's address reaches. If the host's entry has no
  recorded identity, that machine also gets the credentials, tunnels and permissions you chose for the host.
- On a Mac, uninstall normally refuses while Farhelm is open, before it stops anything. If the open app uses a data
  folder other than the default one or the one your shell selects, or is only just starting, uninstall may notice it
  only after it stopped the supervisor. It then removes nothing and says so. No session ends, and opening Farhelm starts
  the supervisor again.
- With Tailscale on for a host, `Match host` blocks in the SSH settings that name the host don't apply. `Host` and
  `Match originalhost` blocks do.
- A window closed maximized reopens maximized, even on a display its old size doesn't fit.
- A microphone that delivers no first audio within five seconds after macOS started the recording counts as failed. What
  you said before, for example before switching to it, is kept, and Farhelm asks you to reconnect it or choose another.

**What was corrected without a new decision**

- Renaming a host while an agent's request to remove it waits doesn't stop the removal. Only another address does.
- The rules no longer promise that automatic updates never delay the check Farhelm makes when you add a host. They can,
  because both kinds of check share four places.
- A sync of the host list also brings back a crashed host connection, and Retry clears the host's saved wait for a
  sign-in.
- A session shows no status, even if it was known to have exited, when Farhelm can't tell whether its agent still runs
  and won't find out by itself. Showing "exited" could be wrong then.
- Hosts panel: the hover text of a host that is too new names the protocol versions only when they differ. Always update
  saves the setting once and shows it as on only after that. A host's row explains only the step that prepares a
  snapshot, and the hover card explains every step.
- The list of hosts that need attention includes a host managed by another Farhelm.
- Mac installer: it clears what an interrupted run left behind before it looks at the installation, so a refused update
  may have done that much. `~/Applications` may be a link you made.
- The rule on saving a credential now quotes what Settings already shows: "Saved, but couldn't deliver to ...".
- The title bar Farhelm draws on Linux has a rule of its own (R-8DCBW).

**Where the texts differ from the ones in the plan**

You had approved the texts for uninstall, Tailscale and one of the two status rules. The changes to the uninstall and
Tailscale rules accept nothing new. The status rules now also name a second cause, which came with another plan, not
with this one.

- **Uninstall (R-VNP95).** The plan's sentence also accepted an app that uninstall can't notice at all, not even late.
  Your decision covers only an app noticed late, and so does the main uninstall rule (R-VXAVN). The sentence now says
  so. The open case is below.
- **A lost status (R-4MQ7F and R-CZ0W6).** The plan named one cause: Farhelm permanently refused to reconnect to an
  agent that it shows in its own chat view. A change that landed before this plan (#6182, #6318) added a second, for any
  agent: Farhelm finds signs of a newer start of the session but can't read it. Both rules now name both causes. You had
  approved R-4MQ7F's text with the first cause only. R-CZ0W6's text was in the plan, but not among those you approved.
  The rule on dictation (R-D30DP), which the plan didn't list, repeated the old claim and was corrected too.
- **Tailscale (R-4B4CD).** "With one accepted limit" became "with an accepted limit". Execution found a second limit,
  about `%h`, so "one" would have been wrong. You haven't accepted that one, and the rule doesn't mention it; the
  question is below.
- **The Linux title bar (R-8DCBW).** Its summary also says that there is no bar in fullscreen. The sentence that the bar
  does nothing while a dialog is open is marked as undecided; the question is below.

Two smaller things: the microphone limit went into a rule that another plan had rewritten meanwhile, as this plan
foresaw, and one more status rule (R-A2A3P) already had its new sentence.

**One of the 21 was already done.** The list of commands that answer "accepted" had been corrected by #6242 before this
plan started, so there is no PR for it.

**Three notes for the docs writer were added.** Three docs pages need a correction that plans may not make themselves:
which changes refuse an agent's removal of a host, `Match host` with Tailscale on, and that uninstall asks before it
stops the supervisor. The notes wait for the next docs refresh.

### Open questions and possible follow-ups

- **While a dialog is open, the title bar Farhelm draws on Linux does nothing.** You can't move, minimize or close the
  window with it, so the window can seem stuck. The new rule describes this and marks it as undecided, because the
  review queue lists it as a defect (`open-dialog-freezes-window-bar.md`, which also covers dragging on a Mac). This
  plan allowed no program changes. Either accept it, or let the bar keep working while a dialog is open, which the
  finding describes a fix for. I recommend letting it keep working, decided when that finding is triaged and before a
  Linux release. With the quick switcher or the shortcut list open, a press on the bar closes that dialog instead.
- **With Tailscale on, `%h` in the SSH settings doesn't mean the host's name either.** SSH replaces `%h` with the
  machine's Tailscale address. A key file named after the host, such as `~/.ssh/%h.key`, isn't found then, and sign-in
  can fail, also in a `Host` block. You accepted the `Match host` limit, not this one, so the rule doesn't mention it. I
  recommend accepting it for the same reason and adding one sentence. The alternative is to pass the address to SSH in
  another way, which would lift both limits but changes how Farhelm connects.
- **A Mac app that uninstall can't see at all.** If a developer starts the app with their own `farhelm` program and
  their own data folder, uninstall may not notice it and removes the installed app while it runs. Reading the code
  showed no loss of data or sessions, but what the open app does once its files are gone was not examined. Your decision
  doesn't cover this case, so no rule accepts it, and it needs a decision: accept it, or have such an app mark its
  version as in use. It waits for triage in the review queue (`uninstall-misses-app-with-override.md`). I recommend
  accepting it, because it affects development only.
- **Two rules still promise a little too much about automatic updates.** They say that automatic updates never hold up
  setups, updates and uninstalls that you start (R-5PK8W, R-R4XDT). That holds for the work itself. But each of these
  starts with a check of the host. At most four such checks run at once, and an automatic update's check can be one of
  them. If all four places are taken, yours waits until one is free; a slow host can hold its place for many seconds.
  You approved the wording of the first rule (R-5PK8W) with this plan, and changing a promise is your decision, so I
  left both. I recommend that both promise only that the work itself is never held up, and that a similar sentence in
  the rule on those shared limits (R-WWEPC) is corrected with them.
- **An accepted limit on microphones seems to be out of date.** A rule still accepts that a microphone that stops
  sending sound data in the middle of a recording, without an error, can keep a sandbox awake indefinitely (R-AM9XZ). By
  the code, the app now ends such a recording after five seconds and keeps what was said. A pause in speaking is not
  affected. You accepted that limit yourself, and no finding of this plan is about it, so I left it. I recommend
  removing it from the rule in a small follow-up.
- **One case where a maximized window doesn't reopen maximized.** If you maximize the window within about a second of
  the very first launch and never restore it, Farhelm doesn't remember it. The corrected rule doesn't mention this. It
  was found by reading the code, is older than this plan, does little harm, and ends once the window has had an ordinary
  size. This plan allowed no program changes. I recommend leaving it.
- **The Mac installer can say "nothing was changed" after it cleared something.** The plan left this wording alone
  because the updater's message only goes to a log. Three other refusals with the same words do show in Terminal: a link
  or a file where the app needs a folder, and a folder where it needs a file. If an earlier run was interrupted, the
  installer has already cleared that run's leftovers by then, or put back an app it had set aside. None of your data is
  touched. This plan allowed no program changes. I recommend leaving it.
- **No test covers a removal that goes ahead after a rename, or an agent's edit refused because the host got another
  address.** The rules now state both clearly, and the code does both. I left them out because the plan asked for no
  tests here and the behavior isn't new. The risk is small: a later change could break either without a test failing. I
  recommend adding both with the next change to agents' host requests.

### The PRs

- #6624: a stalled network drive that holds checkouts.
- #6625: which machine an Update of a silent host reaches.
- #6626: a rename while an agent's removal request waits, with a note for the docs writer.
- #6627: which open Mac apps uninstall notices in time, with a note for the docs writer.
- #6628: `Match host` with Tailscale on, with a note for the docs writer.
- #6629: five rules about the Hosts panel and the attention list, with one new test case and one added check.
- #6630: a window closed maximized, with its test changed to cover it.
- #6631: the order in which the Mac installer works, and a linked `~/Applications`.
- #6632: a session whose status Farhelm can't find out.
- #6633: the five-second limit for a microphone.
- #6634: the words for a credential that couldn't be delivered.
- #6635: what revives a crashed host connection.
- #6636: what automatic updates can and can't delay.
- #6637: the title bar drawn on Linux.

### Checks

The builds and tests ran on a rented Linux machine, the other checks on the executor's.

- `cargo nextest run -p farhelm-gui -p farhelm-desktop -p farhelm-helm -p farhelm-supervisor -p farhelm --locked -E <filter>`
  on the tree of `f5dd7585bb`: every test that this plan changed or that a rule newly names, and all tests of the Linux
  title bar and the saved window size. 43 passed; run `960502fa-f6c4-41a0-9005-c8db0a5d115b`. A first run,
  `644eaeba-661e-4ff7-943a-a3ca3eec3e71`, didn't compile, because a new test case lacked two fields.
- `cargo nextest run -p farhelm-gui -p farhelm-helm -p farhelm --locked -E <filter>` on the tree of `4016a00630`, after
  comments were edited and one check was added to a test about a host that is too new: that test, the tests of the
  attention list and the one for Always update. 34 passed; run `abf26a8c-040f-4d7c-98fa-5ce0655f7f79`.
- `cargo clippy --all-targets -- -D warnings` for the same packages on the same two trees: clean.
- On the final commits: `python3 -B scripts/spec-for check` (0 errors), `dprint check` on the changed Markdown files,
  `cargo fmt --check`, `python3 scripts/check-agents-md.py`, `python -B scripts/check-test-sleeps.py` and
  `python3 releasing/check-changelog.py format`: clean. I left the triage archive out of the Markdown check, because it
  already had formatting differences before this plan. The docs notes are excluded by the project's settings.

Reused: both test runs and Clippy, for the final commits. After the second run, only one entry in a list of rules, the
PR links in the triage archive and the three docs notes were added, and none of them is compiled.

Skipped, with the reason:

- The rest of the test suites, the end-to-end tests and the installer script's scenarios: only comments, rule texts,
  notes and test code changed, and no other test can show anything about them.
- Tests on a Mac: none was used. The rules about the Mac app, its installer and the microphone were compared with the
  code. The named tests for the app and the installer also run on Linux. The five-second microphone limit has no test,
  and its code builds only on a Mac.
- A changelog entry: nothing a user can see changes.

### The review gate

- **Code review.** A separate reviewer read each of the 14 PRs. They found the test case that didn't compile, a
  misleading sentence in several PR descriptions, and comments that still made an old claim. All of it is fixed.
- **Review against the rules, per PR.** Nine PRs were clean. Five needed small corrections, all made: #6626 and #6631
  (one outdated comment each), #6627 (the uninstall sentence described above, and a missing entry in the lists that say
  which rules apply to which code), #6632 (two missing entries in those lists) and #6637 (the Linux title bar).
- **Review against the rules, whole stack.** Four reviewers read the finished stack against all the rules it touches.
  They found one more missing entry in those lists, for #6632. It was added, and a further reviewer found the result
  clean. After that, only the PR links in the triage archive and the three docs notes were added. I compared the notes
  with the rules they cite myself.
- **Review of in-app wording.** Skipped, because no text in the app changed.
