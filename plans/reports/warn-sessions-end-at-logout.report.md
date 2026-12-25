### What this was about

Farhelm promises that sessions keep running when you close the app or lose the network. On a Linux host that depends on
a system setting called lingering. Without it, the system may stop everything the account runs once its last login ends,
and Farhelm's own SSH connection can be that last login. Host setup said only that Farhelm there "starts at login, not
at boot". The check of container hosts didn't look at the setting at all, so a host could show as ready and still lose
its containers when you closed Farhelm.

On 2026-12-24 you decided that host setup should say this and give the administrator's command. For container hosts you
chose to warn and offer a button that keeps sessions running after logout, with the check itself changing nothing. On
the planning page you approved showing the warning in New session and in Settings → Containers. This plan builds that.

### Things you should know

- **Host setup says it before and after.** The setup question for a Linux host now says that if the setting is refused,
  sessions may end when the account's last login closes. A run that could not turn it on repeats that and shows
  `sudo loginctl enable-linger` with the account's name. Setup still completes. Update asks no question, as before, and
  says the same in its finished run.
- **A refusal doesn't count when the setting is already on**, for example because an administrator ran the command.
  Setup, Update and the button then report success. The plan did not ask for that; without it, every later Update would
  repeat the warning.
- **The warning after a run is easy to miss.** With Details off, a host's row closes after a run that finished with a
  warning, and an Update never opens it. The message is there when you open the row. Hosts behaved this way before this
  plan, and the plan did not cover it.
- **Container hosts warn in New session and in Settings → Containers.** Both show the same text, the **Keep sessions
  running** button, a line saying that it applies to everything the account runs there, and the administrator's command.
  Launching works either way. Pressing the button in one place makes it busy in both, and a refusal shows in both.
- **The check never turns the setting on.** Host setup and Update do try to on the hosts they manage, as they did
  before. So on a machine that is both a container host and an ordinary Farhelm host, an automatic Update can also turn
  it on.
- **Only a clear "off" warns.** If the setting can't be read, Farhelm shows nothing and writes a line to its log.
- **A slow host.** After 20 seconds the app says that the host did not answer and that it may still turn the setting on.
  Farhelm waits up to a minute for the host. Unless the host clearly refused, it then checks the host again, so the
  warning goes away if the change was made. A refusal that comes after the 20 seconds is only in Farhelm's log.
- **An unusual account name is not put into the command.** The command starts with `sudo` and the name comes from the
  host, so anything but a plain name is shown as `<account>`.
- **Nobody watched sessions end at logout.** That comes from systemd's documentation and one of our test scripts, so
  every message says "may".

### Open questions and possible follow-ups

- **A second press of Enter in New session can launch.** If you press the button with Enter, it disappears a moment
  later when the warning clears, and keyboard focus moves to the closest control. There, a fresh press of Enter launches
  the session, as it does on most controls of that dialog, perhaps before you finished setting it up. Holding Enter down
  does nothing there, since a change that landed in the meantime made a held key stop when focus moves. The plan asked
  for the closest control, so this was left as it is. When a sandbox snapshot build finishes, focus goes to a button
  that opens Settings instead, for this reason. Doing something similar here needs either a new control in the dialog or
  focus on Cancel, where a stray Enter would throw away the draft. That is a product choice, so it is left to you.
- **User docs.** The page on adding a remote host still says only that Farhelm starts at login when the setting is
  refused, not that sessions may end. Pages that say sessions keep running don't mention the exception, and the
  container pages don't mention lingering. Code changes may not edit those pages, so a note for the next docs refresh
  covers all of it.

### The PRs

- #6138: host setup says when sessions may end at logout, with the administrator's command.
- #6155: container hosts warn about it in New session and Settings → Containers, with the button.

### Checks

The stack was rebased onto a newer main before the wording changes. The only conflicts were in the lists of review
findings and decisions.

Run now, on this Linux machine, on the rebased stack with the final wording:

- `cargo nextest run -p farhelm-helm -p farhelm-gui --lib`, limited to lingering, containers, host setup, the launcher's
  environments and recipes, the shared button and keyboard focus: 446 passed, 0 failed; run
  `4bad4489-c945-4b3c-bd0b-a4967a97e107`.
- A full update of the app's reference screenshots: only the setup question and the two warning pictures changed, dark
  and light. All six were looked at and published; run `c1f89b63-b96d-42b2-bea7-63319870e7ad`.
- The spec tree check, the changelog format check, the test sleep check and formatting: clean.
- Clippy for the helm, the app and the messages between them, tests included: clean.

Reused from before the rebase. Since then the plan's own code changed only in the wording and in one comment. Two helm
changes landed on main meanwhile: hiding unusual proxy passwords in container errors, whose tests are in the run above,
and refusing a flag in Claude's custom permission settings, which has nothing to do with this work.

- The whole helm suite (`cargo nextest run -p farhelm-helm`): 2382 passed, 2 skipped; run
  `73190f6d-d600-476b-a47b-8629d3922fd1`.
- With the original 20-second limit put back on purpose, the test for a late success fails, as it should; run
  `060bc43d-8ba4-44fa-8439-c1452344825c`.

Skipped, with the reason:

- Turning lingering on for a real account, and watching sessions end at logout: the tests script the host's answers. A
  real test would change this machine's login settings, and the plan asked for no experiment.
- End-to-end, installer and provisioning runs: no installer, supervisor or message format between hosts changed. The
  shell text that host setup runs to turn lingering on did change; its test runs it in a real shell with a stand-in for
  `loginctl`.
- The Mac: nothing in the change is specific to it, and no Mac was used.

### Reviews

- **Code review** (Opus, high effort), once per PR. The first PR had three findings: two were fixed, and the third is
  the closed row described above. The second PR had eight, all addressed. The most important: Farhelm gave up on the
  host at the same moment it told you that the change might still go through, so a late success would almost never have
  cleared the warning.
- **Spec-compliance review**: both PRs were reviewed, then corrected locally, in wording and references only. The review
  of the whole stack was clean. After it came two comment citations, a PR link, the rebase and the wording fixes, which
  were checked locally: they change no rule and bring no new rules into play. Two approved summary lines differ from the
  plan's text. The one on container hosts (R-8A4M7) said that Farhelm turns the setting on only when the user chooses;
  it now says that host setup and Update may do so too, as they already did. The one on the setup question (R-QS055) now
  also says that a run that could not turn the setting on repeats the warning and gives the administrator's command,
  which the plan had only in the rule's detail.
- **User-facing text review**: five wording fixes, all taken word for word. This machine is signed out of Antigravity,
  so the plan was blocked on this review, and the landing monitor ran it on its own machine (Gemini 4 Neon, high effort,
  over both PRs). The fixes split the long sentences in the setup question and the finished run, say "on this host"
  instead of "here", and make clear that a slow host may still turn the setting on. The review also settled that the
  setup question needs no administrator's command, since nothing has been refused yet at that point. It was not run
  again, because no other wording changed.
