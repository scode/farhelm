# Follow-ups after making host uninstalls complete and honest

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of host-uninstall-is-complete
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Local and remote host uninstalls now report honestly whether removal started, give working follow-up commands and manual
steps, name kept data folders and leftover agent hook files, keep Mac hooks quiet while the Mac app is being replaced or
upgraded, refuse to stop a mismatched remote Mac background service, and close the host's tunnels. Five follow-up
questions came out of reviewing these changes:

1. **Grok and Antigravity hooks breaking after uninstall:** When Farhelm asks permission to set up its hooks for Grok
   and Antigravity, the consent dialog promises that when you run those agents outside Farhelm, the hooks quietly do
   nothing. Because uninstalling Farhelm leaves the hook files behind (naming them so you can remove them yourself if no
   other Farhelm installation on the same account shares them), once Farhelm is uninstalled those hooks try to run a
   missing program instead of quietly doing nothing. Should Farhelm leave both the dialog and hook commands as they are,
   leave this unscheduled for later, reword the consent dialog to say the hooks expect Farhelm to be installed and
   should be removed on uninstall, or update the installed hook commands so they quietly do nothing when Farhelm is
   gone?
2. **Linux uninstall refusal inside a sandbox or container:** On a remote Linux machine (rather than a standalone Linux
   installation), running `farhelm uninstall` in a terminal refuses and tells you to choose **Uninstall** in that host's
   menu in the Farhelm app (alongside separate steps for a standalone Linux installation). However, if you run that
   command inside a disposable Linux sandbox or container that Farhelm created, its host menu has no **Uninstall** item
   — it offers **Delete sandbox** or **Delete container**, which removes the entire environment and its files. Should
   Farhelm leave the refusal advice as it is, or broaden it so it covers deleting sandboxes and containers too?
3. **Three older macOS uninstall refusals omitting the retry line:** Newer macOS `farhelm uninstall` refusals that stop
   before removing files say that nothing was removed and add "Fix the problem, then run uninstall again." Three older
   macOS refusals — when the app folder cannot be opened, when re-checking the installation after confirmation fails,
   and when a background service record cannot be read — state the error and say nothing was removed without adding that
   retry sentence. Should Farhelm leave them as they are, or add the retry sentence to all three for consistency?
4. **Checking a remote Mac's background service before uninstall:** Before uninstalling a remote Mac host, Farhelm
   verifies that the Mac's background service uses the same data folder as the connected host by reading the
   undocumented text output of Apple's service-inspection tool. This passed on current macOS 15 and 26, and if a future
   macOS release changes that layout, remote Mac uninstalls refuse safely while **Remove** still takes the host off the
   list. Should Farhelm leave the check as it is and adapt only if a future macOS changes the format, or add a fallback
   that reads the running service's command line from its process ID?
5. **Anything else needed after these changes:** Beyond those four questions, does anything else in these uninstall
   changes need a fix, follow-up, or decision?

## As the user

1. I let Farhelm install its hooks for Grok or Antigravity because the consent dialog promises that outside Farhelm they
   quietly do nothing. Months later I uninstall Farhelm — on my own computer or on a remote host from its menu — and
   either overlook the leftover hook line or skip logging back into the remote machine to delete one file. Next time I
   use Grok or Antigravity on its own, every session tries to launch a program I removed instead of staying quiet.
2. I open a terminal inside a Linux sandbox or container that Farhelm created and run `farhelm uninstall`. Farhelm
   refuses and tells me to choose **Uninstall** in that host's menu in the app. I open that host's menu and find only
   **Delete sandbox** or **Delete container** — a much bigger action than uninstalling — and hesitate over whether I
   found the right command or am about to erase my files.
3. On my Mac, I run `farhelm uninstall`, confirm, and hit an unusual file error before any files are removed (for
   instance, the app folder cannot be opened or a service record cannot be read). Farhelm prints what failed and says
   nothing was removed. I look at the error, fix it, and run the command again; I would not miss an extra sentence
   telling me to retry.
4. I uninstall Farhelm from a remote Mac through its host menu. Today on macOS 15 and 26 it verifies that it is stopping
   the right background service and finishes cleanly. If a future macOS release changes Apple's inspection output, I
   want Farhelm to refuse rather than stop another installation's sessions, let me take the host off my list with
   **Remove** if needed, and fix the check in a Farhelm update.
5. I uninstall Farhelm from this computer or a remote host. It tells me what happened, names every standard data folder
   it found (plus any custom state folder active in my terminal) and any leftover hook files, and closes the host's
   tunnels. If I instead rely on the website's uninstall guide while using a custom state folder setting, the guide
   still tells me to delete that custom folder _instead_ of the default one — which could leave saved credentials behind
   in the default folder if the desktop app used it — even though the uninstaller itself prints both folders when I run
   it. And if I keep a second Farhelm installation on the same account, deleting the named hook file without knowing it
   could be shared might surprise me, even though the other installation would recreate it next time.

## Decision

1. **Grok and Antigravity hooks breaking after uninstall — confident:** Plan a follow-up to update the installed Grok
   and Antigravity hook commands so they check whether Farhelm is still present before running it and exit quietly when
   it is gone (returning the empty response Antigravity requires so it treats the hook as doing nothing), keeping the
   consent dialog's promise true even after uninstall while uninstall continues naming the leftover hook files.
   Rewording the consent dialog was turned down because it shifts a clean guarantee onto a manual chore months later
   (and on a remote host uninstall, the leftover hook files are listed during the confirmation step rather than repeated
   in the brief completion notice), leaving standalone Grok and Antigravity invoking a missing program. Deleting the
   hook files automatically during uninstall was not chosen because another Farhelm installation on the same account may
   share them.
   - _Limits:_ Hook files installed by earlier versions of Farhelm will not have the guard until Grok or Antigravity is
     started once under an updated Farhelm (avoidable only by modifying agent configuration files outside a consented
     launch, which Farhelm avoids; small, as a one-time upgrade transition). Uninstall still leaves harmless hook files
     on disk until you delete them (necessary while another Farhelm installation on the same account may share them;
     small once the hooks exit quietly).
2. **Linux uninstall refusal inside a sandbox or container — confident:** Plan a follow-up to broaden the Linux refusal
   advice so it tells you to choose **Uninstall** in that host's menu for an ordinary remote host, or **Delete sandbox**
   / **Delete container** for a sandbox or container — making clear that deleting removes the entire environment and its
   files — while keeping its separate steps for a standalone Linux installation. Detecting the host type from inside the
   machine was turned down as unnecessary complexity for a rare path; writing "Uninstall or Delete" without explaining
   the difference was turned down because deleting destroys the environment and its files rather than just uninstalling
   Farhelm.
   - _Limits:_ The message names both ordinary remote hosts and sandboxes or containers instead of tailoring itself to
     the machine you ran it on (avoidable by detecting the host type from inside; small, because a single clarifying
     clause is clear). Farhelm still does not offer to uninstall itself from a sandbox or container while keeping the
     disposable environment in the app (necessary unless Farhelm managed environments without its own software; small,
     because disposable environments are meant to be deleted as a whole once you no longer need their contents).
3. **Three older macOS uninstall refusals omitting the retry line — confident:** Leave the three older macOS refusals as
   they are for good. All three truthfully state what failed and that no files were removed (and if one background
   service was already stopped before reading another service's record failed, that refusal also tells you how to
   restart the stopped service), and mechanically appending a generic retry sentence risks awkward duplicate advice
   where the installation re-check already gives specific repair instructions.
   - _Limits:_ On those three rare errors, the output does not explicitly add "Fix the problem, then run uninstall
     again." (avoidable with small wording edits; small, because someone running a terminal command who is told what
     failed and that nothing was removed already knows they can fix it and retry, and the uninstall guide describes
     retrying).
4. **Checking a remote Mac's background service before uninstall — confident:** Leave the remote Mac service check as it
   is for good, refusing safely rather than stopping the wrong service if a future macOS release changes Apple's output
   layout, and update Farhelm only if that happens. Adding a speculative fallback that reads the process command line
   from its process ID was turned down because it would still depend on the same Apple tool to identify the running
   service and its configuration, standard process listings lose spaces inside folder paths, and it would add unverified
   code against an unknown future change.
   - _Limits:_ If a future macOS release changes Apple's service-inspection output format, remote Mac uninstalls will be
     refused until Farhelm is updated, while **Remove** continues taking the host off the list (necessary, because Apple
     provides no documented machine-readable interface for inspecting these services over SSH; small, given verification
     on macOS 15 and 26, safe refusal behavior, and infrequent remote Mac uninstalls).
5. **Anything else — tentative (recommendation):** Nothing else needs to be scheduled beyond items 1–4. The website
   uninstall guide's error telling people who use a custom state folder setting to delete that folder _instead_ of the
   default folder (which could leave saved credentials behind if the desktop app used the default folder) is already
   planned for the next documentation update, and the uninstaller itself already prints both the default folder and any
   active custom state folder before and after removal. The other remaining rough edges — other custom data, project, or
   Grok hook folders that the uninstall command cannot see from its own environment not being listed by name, a narrow
   overlap where a remote host's background service is failing to start on a data folder already in use by a manually
   started Farhelm, brief errors from agents still running during a Mac uninstall, and deleted project checkouts sitting
   in Farhelm's Trash staying on disk after a host is removed — were either already accepted, are already planned
   separately, or are addressed by item 1. One member recommended also qualifying the hook-cleanup wording in both local
   and remote uninstalls to mention that another Farhelm installation on the same account may share the hook file, and
   prioritizing the uninstall guide's data-folder deletion fix.
   - _Limits:_ Until the next documentation update lands, the website uninstall guide still lags behind the uninstaller
     on custom state folders, leftover hook files, and closed tunnels — including telling users with a custom state
     folder setting to delete only that folder (avoidable by updating the guide sooner rather than waiting for the next
     docs update; small for most users because few set a custom state folder and the uninstaller itself names both
     folders when run, though worth updating promptly if the next docs update is far off). Uninstall tells you to delete
     leftover hook files without warning that a second Farhelm installation on the same account may share them
     (avoidable with one short qualifying clause; small, because multi-install accounts are uncommon and the second
     installation recreates its hook on its next consented launch). Other custom data, project, or Grok hook folders
     that the uninstall command cannot see from its own environment are not listed individually (uninstall states up
     front before you confirm that custom locations stay untouched), deleted project checkouts in Farhelm's Trash can
     stay on a removed host without a warning (already planned separately), an agent left running through a Mac
     uninstall may briefly show an error, and during the brief moment a remote host's background service is failing to
     start on a data folder already in use by a manually started Farhelm, remote uninstall cannot tell whether the
     service or the manually started copy owns that folder (all small and either already accepted or planned
     separately).

## Why

1. Users agree to Grok and Antigravity hooks on the explicit promise in `hook_setup.rs` (`consent`) that outside Farhelm
   they "quietly do nothing." Rewording the dialog leaves standalone Grok and Antigravity invoking a missing binary
   whenever cleanup is skipped — especially after remote uninstalls, whose post-uninstall notice does not repeat hook
   file paths. Both `agent_kind/grok.rs` and `agent_kind/antigravity.rs` already write POSIX shell-quoted commands via
   `hook_command`, so guarding the command to check whether the executable exists before `exec`ing it (preserving the
   parent-process link Farhelm uses to identify the agent) and otherwise exiting 0 (printing `{}` for Antigravity) is
   tiny, fixes the root cause — including for custom `GROK_HOME` hook files that uninstall cannot see — and matches the
   2026-12-24 ruling (`messages-tell-the-truth`). Existing consented launches already rewrite hook files whose contents
   differ. The follow-up should verify how Grok and Antigravity invoke hook commands when the login shell is non-POSIX
   (such as `fish`, wrapping in `/bin/sh -c` if needed) and confirm both run through a shell; if either does not,
   rewording the dialog (Option C) is the fallback for that agent.
2. Although running `farhelm uninstall` inside a disposable sandbox or container is rare, the current text in
   `crates/farhelm/src/uninstall/ownership.rs` (`linux_way_on`) points to a menu item (**Uninstall**) that does not
   exist on sandboxes or containers (`hosts/menu.rs` offers **Delete sandbox** / **Delete container**). Under the
   2026-12-24 ruling, every piece of advice that cannot work gets the smallest correction that makes it true. One
   clarifying clause in `linux_way_on` (and its tests) fixes it with zero detection logic and makes clear that
   **Delete** removes the entire environment and its files so users do not treat Uninstall and Delete as synonyms.
3. The three older macOS refusals in `uninstall.rs` and `uninstall/app.rs` (`nothing_removed`) tell the truth: what
   failed, the system error, and that nothing was removed (with restart advice if another service was already stopped).
   They only trigger when an app folder, installation check, or service record that succeeded moments earlier fails
   immediately after confirmation. In addition, the re-check path wraps `ownership::inspect`, which can already carry a
   specific repair instruction, so mechanically appending `"Fix the problem, then run uninstall again."` risks clumsy
   double advice for no visible benefit.
4. `JOB_INSPECTION_SH` in `crates/farhelm-helm/src/provisioning/macos.rs` parses `launchctl print` because Apple offers
   no documented machine-readable CLI for `launchd` user-domain jobs, and the check passed via `check-mac-job.sh` on
   real macOS 15.8.3 and 26.7.3. A `ps`-based PID fallback would still depend on `launchctl print` for the PID and
   loaded plist path, introduces a TOCTOU window if the service restarts between queries, loses argument boundaries on
   data-folder paths containing spaces, and adds dead code for a hypothetical future format change — while other Mac
   update/stop paths already rely on the same `launchctl print` output. Failing closed with **Remove** still available
   is the right posture.
5. All ten findings in `host-uninstall-is-complete` landed across commits `a5d5e4d29`–`ab50a3313`. The strongest extra
   point raised in debate is that `website/src/content/docs/docs/get-started/uninstall.md` tells users with
   `XDG_STATE_HOME` to delete that folder _instead_ of the default one, risking leftover credentials from a
   Finder-launched desktop app. However, `website/docs-notes.d/uninstall-names-data-folders.md` already captures that
   exact correction for the next docs refresh, and `farhelm uninstall` itself now prints every existing data folder in
   both its preview and completion output. Qualifying `kept_hooks_note` for a second Farhelm installation on the same
   account adds noise for a rare dev-style setup where deleting the hook file is harmless anyway (the other installation
   recreates it on its next consented launch). Trashed checkouts remaining after host removal are already tracked in
   `review_feedback_queue/removing-host-strands-trashed-checkouts.md` and predate this plan, and custom folder paths and
   the brief service-start race with a manually started supervisor were explicitly accepted by the maintainer.

## Where the members differed

- **Q1:** All three members agreed unanimously and confidently on Option D from round 1.
- **Q2:** All three members agreed unanimously and confidently on Option B from round 1 (A and B both stressed that the
  wording must explain that **Delete** removes the whole environment and its files, not just Farhelm).
- **Q3:** All three members agreed unanimously and confidently on Option A from round 1.
- **Q4:** All three members agreed unanimously and confidently on Option A from round 1.
- **Q5:** In round 1, A and C chose Option A (nothing else needed beyond Q1–Q4), while B chose Option B, raising three
  items: prioritizing the existing `XDG_STATE_HOME` deletion-guide fix in `website/docs-notes.d/`, qualifying the
  hook-cleanup wording for accounts with a second Farhelm installation, and warning before host removal about trashed
  checkouts remaining on disk. In round 2, B withdrew the Trash warning (leaving it in the existing review queue) and
  agreed the docs-refresh note needs no duplicate entry, but held Option B to qualify the hook-cleanup wording and
  prioritize the deletion-guide fix; A and C held Option A (with A noting the credentials risk deserves an earlier docs
  fix if the next docs refresh is far off, and both noting that deleting a shared hook file is harmless because the
  other installation recreates it on its next consented launch), leaving a 2–1 tentative recommendation for Option A.
  The best argument against Option A is B's point that leaving the `XDG_STATE_HOME` guide saying "instead" risks leaving
  credentials behind until the next docs refresh, and that explaining _why_ uninstall leaves hook files alone takes one
  short clause.

## Members' answers

### Q1: A, first answer

#### As the user

I let Farhelm set up its hooks in Grok, and months later I uninstall Farhelm. The uninstaller tells me which file to
delete, but I miss it or put it off. Now every Grok session tries to run a program that's gone, possibly showing an
error or pausing each time. I was told those hooks "quietly do nothing", and I'd expect that to hold.

#### Decision

Make the hooks end quietly when Farhelm is gone, so the promise stays true after an uninstall. Uninstall keeps naming
the leftover files.

#### Why

I agreed to the hooks because of that sentence, so the product should keep it. Rewording only asks me to remember a
chore months later, when the app that explained it is gone.

The change is small. The hook command checks that the program exists, then hands over to it. Otherwise it exits
successfully, and for Antigravity it first prints the empty answer that agent expects. The handover should replace the
shell, because Farhelm identifies the agent through the hook's parent process. The next launch with consent already
rewrites hook files whose content differs.

#### What the user would still run into

- A harmless leftover file stays until I delete it. Another Farhelm on the account may use it, so this is a sensible
  limit, and few would be bothered.
- Hook files written before this change stay noisy unless Grok or Antigravity is started once more through an updated
  Farhelm. Nothing can rewrite them after an uninstall.

#### Doubts

I found no proof in the source that both agents run hook commands through a shell, or what they show when the program is
missing. If one doesn't use a shell, reword the dialog for that agent (C).

Option: D Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I let Farhelm set up Grok because it tells me that nothing will happen when I use Grok on its own. Months later I
uninstall Farhelm. I still use Grok every day. I would be surprised to find that every new conversation, and potentially
every prompt, tries to run a program I removed.

#### Decision

Make the hooks quietly do nothing when Farhelm is absent. Keep telling me where they are and how to remove them.

#### Why

I shouldn't have to remember an uninstall instruction to keep another program working normally. The maintainer accepted
a small manual cleanup step, but there's a difference between leaving an unused file behind and leaving a command that
repeatedly fails.

The installed commands already name the executable. They can check for it before invoking it, preserve the normal
invocation when present and provide Antigravity's empty answer when absent. The Mac forwarder already implements the
corresponding behavior during replacement. This also handles a custom Grok folder that uninstall doesn't know about.

#### What the user would still run into

Existing hooks get the improvement only when Farhelm next refreshes them during a launch with consent. Someone who
updates and immediately uninstalls, or has since turned setup off, can still have the old commands. Updating those
proactively would require changing persistent agent configuration outside the agreed setup action. I'd keep the cleanup
advice for that reason.

#### Doubts

I couldn't establish what either agent actually displays when the executable is missing. The failed invocation itself is
clear.

Option: D Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I let Farhelm install its hooks for Grok or Antigravity because the dialog promises that when I run those agents outside
Farhelm, the hooks quietly do nothing. Later I uninstall Farhelm—maybe on my own computer, or on a remote host from the
app's host menu. Uninstall mentions the leftover hook files, but it is easy to miss that line or skip SSHing back into a
remote machine just to delete one file. The next time I run Grok or Antigravity on its own, its hooks keep trying to run
a program that no longer exists and fail. I want the original promise to stay true even after I uninstall.

#### Decision

Plan a follow-up to make the installed Grok and Antigravity hook commands check whether Farhelm is still present and
exit quietly (returning Antigravity's empty JSON reply) when it is gone, keeping the consent dialog's promise true even
after uninstall.

#### Why

Fixing the hook command fixes the cause instead of turning a clean promise into a scarier caveat. Rewording the dialog
still leaves standalone Grok and Antigravity calling a missing program whenever someone skips manual cleanup—especially
after a remote host uninstall, where the post-uninstall notice does not even repeat the hook paths. Checking the code
shows `hook_command` already writes POSIX shell-quoted commands into both JSON files, so guarding them in `grok.rs` and
`antigravity.rs` (testing whether the executable exists before `exec`, and printing `{}` for Antigravity if not) is
tiny, self-contained, and matches the maintainer's ruling that messages tell the truth.

#### What the user would still run into

- Hook files written by older versions of Farhelm will not have the guard until the agent is launched once under an
  updated Farhelm. This is avoidable only by editing agent configs outside consented launches, which Farhelm avoids; as
  a one-time upgrade transition it is small.
- Uninstall still leaves the hook files on disk (naming them so you can delete them) because another Farhelm
  installation on the same account may share them. Once the hooks quietly do nothing, a leftover file is small.

#### Doubts

The follow-up should confirm how Grok and Antigravity invoke hook commands when the user's login shell is not POSIX
(such as `fish`); invoking `/bin/sh -c` avoids shell-syntax surprises if either agent uses `$SHELL`.

Option: D Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I struggle to picture this. I'd have to open a terminal inside a sandbox or container and try to uninstall Farhelm
there, instead of deleting the whole thing from the app. If I did, I'd be told to choose Uninstall in the host's menu,
open that menu, and find only "Delete sandbox". I'd probably work it out, but Uninstall and Delete are very different
acts, so I'd hesitate.

#### Decision

Add a few words so the advice is right for every kind of host: choose Uninstall in the host's menu, or, for a sandbox or
container, Delete, which deletes the whole machine.

#### Why

This is rare and mild, and on that alone I'd leave it. But the maintainer decided that every message giving advice that
can't work gets the smallest correction that makes it true, and accepted only extreme complexity as a reason to skip
one. This is one clause in one shared sentence.

It shouldn't try to detect what kind of machine it's on. Naming both cases is enough. The words must make clear that
Delete removes the machine and the work on it, since "uninstall or delete" could read as two ways to do the same thing.
The app also always asks before deleting.

#### What the user would still run into

The message names both cases instead of only mine. Farhelm could detect the kind of machine, but that isn't worth
building, and a typical user wouldn't be bothered.

#### Doubts

It is rare enough that leaving it would do little harm. Do it together with other wording work.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I'm in a terminal on a container and want to remove Farhelm. I follow its instructions, open the host's menu and find
only **Delete container**. I want to know whether I've found the right command before I risk deleting my files.

#### Decision

Explain that ordinary remote hosts offer **Uninstall**, while **Delete sandbox** and **Delete container** remove the
entire environment and its files. Keep the separate instructions for a standalone Linux installation.

#### Why

The existing advice sends me looking for a command that doesn't exist. Worse, the closest available command does
considerably more than I asked for. Saying “Uninstall or Delete” without explaining that difference would still leave me
guessing.

The Linux refusal knows that it couldn't verify an installation record. That doesn't tell it which kind of host I'm on.
A short conditional explanation works without needing to identify the environment from inside it. This fits the
maintainer's decision to correct advice that can't work.

#### What the user would still run into

Farhelm doesn't offer to uninstall itself separately from a disposable environment while keeping that environment in the
app. Supporting that would require a way to manage a machine after removing the software Farhelm uses to manage it. I
wouldn't build that for someone trying the standalone uninstall command inside an environment they created through
Farhelm. They should know to keep the environment if they need its contents.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I am in a terminal inside a disposable Linux sandbox or container that Farhelm created, and I run `farhelm uninstall`.
Farhelm refuses and tells me to choose **Uninstall** in that host's menu in the Farhelm app. I open the app and open
that host's menu, and there is no **Uninstall**—only **Delete sandbox** or **Delete container**. It is a rare situation,
and I can probably guess what to click, but naming a menu item that is not there makes the advice feel careless.

#### Decision

Plan a follow-up to broaden the Linux refusal advice so it tells you to choose **Uninstall** (or **Delete** for a
sandbox or container) in that host's menu in the Farhelm app.

#### Why

Even though running `farhelm uninstall` inside a disposable sandbox or container is rare and the consequence is minor,
the fix is literally one sentence in `linux_way_on` (`crates/farhelm/src/uninstall/ownership.rs`) plus its test
assertions—zero logic, zero added states, and zero risk. That fits both the maintainer's ruling that every wrong piece
of advice gets the smallest correction that makes it true and the principle that rare small problems are still worth
fixing when the fix is trivial. Keeping **Uninstall** explicit while adding **(or Delete for a sandbox or container)**
keeps the wording exact for ordinary Linux SSH hosts too.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q3: A, first answer

#### As the user

I run `farhelm uninstall` on my Mac and it stops, for example because it couldn't open the app folder. It tells me what
failed and that nothing was removed. I'd look at the reason, fix it and run the command again. I wouldn't notice that
another refusal has an extra sentence telling me to do exactly that.

#### Decision

Leave the three messages as they are.

#### Why

They answer the two questions I'd have: what went wrong, and whether my installation is half gone. Nothing in them is
false, and none of their advice fails. That separates this from messages the maintainer wanted corrected.

"Fix the problem, then run uninstall again" says little that the reason and "nothing was removed" don't already. All
three also need something unusual first, such as unreadable files or an installation that changed between the question
and my answer. Adding the sentence would be easy, but it buys consistency that nobody can see, since no user compares
these refusals side by side. If someone rewrites these messages for another reason, they can use the shared wording
then.

#### What the user would still run into

Three rare refusals don't spell out the obvious next step. Nothing requires that, and removing it would take three small
wording edits. A typical user wouldn't run into it or be bothered.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I've confirmed uninstalling Farhelm and it stops because it can't check something on my Mac. I want to know what failed,
whether anything was removed, and whether my sessions are still accessible. Once I've fixed the problem, running the
command again is what I'd naturally do.

#### Decision

Leave these three messages alone. Keep the specific recovery instructions wherever Farhelm knows something useful about
how to proceed.

#### Why

The three refusals identify the failed check and say that nothing was removed. The service-record failure also tells me
if another service was already stopped and how to start it again. Those are the facts that might change what I do next.

“Fix the problem, then run uninstall again” doesn't explain how to open an inaccessible app folder, recover an
unreadable record or settle a failed installation check. Adding it is cheap, but I don't see a product problem it
solves. The re-check can already carry more specific advice from the underlying failure.

#### What the user would still run into

Someone unsure whether retrying is supported might appreciate the reassurance. Adding the sentence would remove that
small uncertainty. I doubt someone who has just run a terminal command, seen the reason it refused and been told nothing
was removed would be held up by its absence. The uninstall guide also explicitly describes retrying.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

On my Mac, I run `farhelm uninstall`, confirm that I want to remove it, and hit an unusual filesystem error right after
confirmation—the app folder cannot be opened, re-checking the installation fails, or the background service record
cannot be read. Farhelm prints what failed, the system error, and that nothing was removed. I would not feel stuck or
misled just because it did not also add "Fix the problem, then run uninstall again."

#### Decision

Leave these three older macOS refusals as they are for good.

#### Why

Nothing in these three messages is false or misleading: each names the failing step, reports the underlying error, and
clearly states that nothing was removed. They can only trigger if a file or folder that `farhelm uninstall` just
successfully read seconds earlier fails immediately after the confirmation prompt. In addition, the re-check error wraps
`ownership::inspect`, which can itself return a specific repair refusal (such as telling you to rerun the installer), so
mechanically appending "Fix the problem, then run uninstall again" risks awkward double advice. With near-zero user
impact and high rarity, this is not worth another change and wording pass.

#### What the user would still run into

On these three rare pre-removal I/O failures, the error message does not explicitly tell you to fix the problem and run
uninstall again, unlike newer sibling refusals. Adding that sentence to the two raw-I/O paths (and carefully around
`ownership::inspect`) would be a small wording change, but a typical terminal user already knows they can fix the
reported error and retry, so this is small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

Today I see nothing, because uninstalling a remote Mac passes this check. After some future macOS release, I might
choose Uninstall and be told that Farhelm can't tell which data folder the service uses. I'd be annoyed, but my sessions
and data would be untouched. I could take the Mac off my list with Remove, and I'd expect a Farhelm update to fix the
rest.

#### Decision

Leave it. Farhelm keeps refusing when it can't be sure, and the reading gets updated if Apple changes the format.

#### Why

The dangerous mistake would be stopping the wrong service and ending sessions nobody checked. The current design avoids
that.

A fallback adds a second way to answer a safety question, for a format change that hasn't happened. It is also less
dependable. A process's command line, as normally listed, loses the boundaries between arguments, so a folder name with
a space becomes ambiguous. It would still need the process ID, which comes from the same Apple output.

Farhelm already reads other parts of that output when it updates or stops the service on a Mac host. A large format
change would therefore show up in Update too, and a fallback only for uninstall wouldn't rescue it.

#### What the user would still run into

After such a macOS change, uninstalling a remote Mac is refused until Farhelm is updated. Apple promises no stable
format here, so some dependence is unavoidable. A fallback could cover part of it, but a typical user is unlikely to
meet the gap.

#### Doubts

I found no routine check that would notice a format change before a user does.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I'm retiring a remote Mac. I want Farhelm to remove the installation I've been using without stopping another
installation's sessions. If Farhelm can't tell which one it would stop, I want it to leave the Mac alone and explain
why.

#### Decision

Keep the existing check. Adapt it if a supported macOS version changes the output it relies on.

#### Why

The check worked on both macOS versions covered by the landing evidence. It reads the loaded job's arguments, requires
evidence of a running process and compares the resolved data folders. Missing evidence prevents a connected uninstall.

A second way to obtain the arguments would still need a reliable way to identify the right process. It would introduce
another observation at a different moment, including the possibility that the service restarted between observations. It
also wouldn't address every formatting change, since Farhelm already depends on the same inspection to identify the
loaded service file.

I'd keep the existing automated check against a real Mac and respond to an actual incompatibility.

#### What the user would still run into

A future macOS change could prevent uninstalling from the app until Farhelm is updated. **Remove** would still forget
the host but leave the installation there. Another independently verified way to inspect the service could cover some
such changes. This is a small prospective limitation given the evidence on both versions and the infrequency of
uninstalling hosts.

#### Doubts

Passing on two versions doesn't establish future compatibility. I wouldn't promise that every conceivable change to an
undocumented format will be detected.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I uninstall Farhelm from a remote Mac through its host menu. Today, on current macOS releases, Farhelm verifies that the
Mac's background service matches the host I am connected to and uninstalls cleanly. If a future macOS release changes
the format of Apple's service-inspection tool, Farhelm refuses to uninstall rather than stopping the wrong background
service, tells me it cannot confirm which data folder the service uses, and points me to **Remove** to take the host off
my list safely.

#### Decision

Leave the remote Mac service inspection as it is for good, and update it only if a future macOS release actually changes
the tool's output format.

#### Why

`JOB_INSPECTION_SH` in `crates/farhelm-helm/src/provisioning/macos.rs` already relies on `launchctl print` for the
loaded plist path and process ID because Apple provides no documented machine-readable CLI for inspecting `launchd`
user-domain jobs, and the current parser was verified on real macOS 15 and 26 machines. A speculative PID-based fallback
has real downsides: it would still depend on `launchctl print` for the PID and plist path, `ps` flattens command-line
arguments with spaces (breaking paths with spaces), and the fallback would be dead code today against an unknown future
format change. Failing closed with a clear refusal is the right safety posture.

#### What the user would still run into

If a future macOS release changes `launchctl print`'s text layout, uninstalling a connected remote Mac will be refused
until Farhelm is updated (while **Remove** continues to work). This is necessary because Apple does not offer a stable,
documented machine-readable interface for inspecting `launchd` jobs over SSH.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

I uninstall Farhelm from this computer or a remote host. I'm told what happened, what stays and where, and a host's
tunnels close. If uninstall refuses, I learn that nothing was removed and what to do. Beyond the earlier questions, I
can't find an ordinary step where I'd be stuck or misled.

#### Decision

Nothing more is needed beyond the answers to Q1 to Q4.

#### Why

I went through what else the report lists:

- **Errors from agents still running after a Mac uninstall.** This needs me to uninstall while agents are running. The
  errors are brief and end with those agents. For Grok and Antigravity, the Q1 fix covers it too.
- **A service that is just failing to start beside a Farhelm started by hand.** The maintainer approved this narrow gap.
- **Custom checkout and data folders aren't named.** The preview says that custom locations stay untouched, which is
  true.
- **The docs pages don't mention kept folders, hook files or closed tunnels.** Notes for the next docs refresh are in
  place.
- **No real host was uninstalled from start to finish.** Automated tests cover the logic, and the Mac reading was
  checked on two real macOS versions. That doesn't justify asking for a manual test.

#### What the user would still run into

- Until the next docs refresh, the website says less than the uninstaller does. Refreshing the pages would remove this,
  and the uninstaller itself says it at the right moment.
- An agent left running through a Mac uninstall may show a brief error. A typical user wouldn't be bothered by either.

#### Doubts

I read the plan's report and the main code paths, not every line of all six commits.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I uninstall Farhelm and want to know what's left. The uninstaller names each standard data folder it finds, before it
asks and again when it finishes, along with any leftover hook files. If I follow the website instead, I could delete one
data folder and miss the other, which may hold credentials. That matters, but only if I use a custom data location and
overlook what the uninstaller just printed.

#### Decision

Nothing new is needed beyond Q1 to Q4. The website's deletion instructions should be corrected in the next docs refresh,
where a note already asks for it.

#### Why

- **Deletion instructions:** B is right that the guide is wrong. The existing note describes this exact mistake and its
  risk to credentials, so another follow-up would only repeat it. If someone edits the docs directly for Q8, they should
  fix this sentence too.
- **Shared hook files:** Deleting them does little harm to a second Farhelm. It writes them again the next time it
  starts that agent with the hooks allowed. Few people have two installations on one account, so an extra caution would
  mostly puzzle everyone else.
- **Trashed checkouts:** This is a real gap, but it predates this change and wastes disk space rather than losing work.
  It is already queued as `removing-host-strands-trashed-checkouts.md`, and hidden spare copies have their own item.

#### What the user would still run into

- Until the docs refresh, the guide can point to only one of two data folders. Editing one passage removes this. Few
  users set a custom location, and the uninstaller names both.
- Trashed checkouts can stay on a removed host without a warning. The queued fix would add one. Most users would lose
  only disk space.

#### Doubts

If the next docs refresh is far off, the deletion instructions deserve an earlier fix because credentials are involved.

#### What changed

B's credentials point made me take the docs error more seriously than in my first answer. It didn't change my choice,
because B's first and third items are already recorded and the second has little consequence.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I'm clearing Farhelm off a machine before handing it back. I follow the guide to erase saved credentials and delete the
folder it tells me to delete. I'd be concerned to learn that the desktop app kept another copy elsewhere. I also want to
know if removing an agent hook would affect a second Farhelm installation I still use.

#### Decision

Correct the saved-data deletion instructions and qualify the hook cleanup advice in both uninstall paths. Explain that
managed checkouts, including those in Trash, can remain separately, and tell me to review Trash before removing the
host.

#### Why

The guide currently tells someone who set `XDG_STATE_HOME` to delete that folder **instead** of the default one. An app
opened from Finder can use the default while the terminal uses the other. The new command output accounts for both, but
the guide's deletion instructions can still leave credentials behind. The existing docs note identifies this correctly.
I'd prioritize that correction.

The hook message says to delete the file or folder without mentioning another installation. Farhelm checks existence,
not ownership. A short qualification would explain why it leaves the decision to me.

Finally, trashed checkouts live under checkout roots. Removing the host takes away the convenient way to inspect them. A
warning needs no inventory of every checkout.

#### What the user would still run into

Someone using custom locations must still account for them. Discovering every earlier configuration would require
records Farhelm doesn't necessarily have. The previously accepted service-start timing gap remains small, requiring a
manually started supervisor and a competing service starting on its occupied folder at that moment. Stronger process
identification could narrow it.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I have two Farhelm installations using the same account. I uninstall one and follow its instructions to delete the hooks
it left behind. I'd expect a warning if that could interfere with the installation I'm keeping.

A more consequential surprise would be following the uninstall guide to erase my saved credentials and leaving them
behind in another data folder.

#### Decision

Qualify the hook cleanup instructions in both uninstalls so they say to delete the files only if no other Farhelm
installation uses them. Prioritize the existing correction to the guide's data deletion instructions.

#### Why

The reason Farhelm leaves the hooks alone is precisely the reason the user should know before deleting them. Both
uninstall paths share the same sentence, so this is a small wording change.

The guide explicitly directs users with `XDG_STATE_HOME` to delete that folder instead of the default one. Both can
contain data. The existing docs note accurately identifies the problem, so it needs no duplicate entry.

#### What the user would still run into

Users must decide whether another installation needs the hooks. Automatically establishing that would require tracking
which installations share them, an unnecessary complication for this uncommon setup.

Trashed checkouts can remain outside the data folder and disappear from the app's Trash when the host goes. A warning
before removal would help. This already has a separate review finding, which I'd leave for ordinary triage.

#### Doubts

None.

#### What changed

A and C persuaded me that existing documentation notes adequately record the outstanding corrections. I also withdraw my
request to schedule the Trash warning here. Neither addresses the missing qualification in the cleanup instructions
themselves.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

Looking across local and remote uninstalls after these changes, uninstalling tells the truth about whether removal
started, gives working commands and manual steps, names kept data folders and leftover agent hooks, keeps Mac hooks
quiet during replacement, refuses to stop a mismatched remote service, and closes the host's tunnels. Aside from the
four items already raised in Q1–Q4, nothing left over would surprise me or leave me stuck.

#### Decision

Nothing else needs to happen beyond Q1–Q4.

#### Why

All ten findings in the plan are settled across commits `a5d5e4d29` through `ab50a3313`. The remaining documented gaps—a
Grok hook file under a custom `GROK_HOME` that uninstall cannot see, the brief window where a failing service shares a
folder with a hand-started supervisor, and un-named custom checkout/data folders—were explicitly accepted by the
maintainer and covered in the rules. Documentation refresh notes for data folders, hook files, and closed tunnels are
already in `website/docs-notes.d/`, and tunnel cleanup is cleanly shared in `delete_registered_host`.

#### What the user would still run into

- A Grok hook file placed under a custom `GROK_HOME` unknown to the uninstall command, and custom checkout or data
  folders outside the standard locations, are not individually named (the preview states that custom locations stay
  untouched). These are avoidable in principle (e.g., reading app settings for custom folders) and small; the maintainer
  already accepted them.
- In the brief moment a host's service is failing to start on a folder already held by a hand-started Farhelm, remote
  uninstall cannot distinguish the two. This narrow gap was explicitly accepted and is small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

When I uninstall Farhelm from my computer or a remote host, it tells me honestly whether removal started, gives working
commands and manual steps, names each kept data folder and leftover agent hook file, keeps Mac hooks quiet during
replacement, refuses to stop a mismatched remote service, and closes the host's tunnels. Beyond Q1–Q4, nothing left over
from these changes would leave me stuck or mislead me.

#### Decision

Nothing else needs to happen beyond Q1–Q4.

#### Why

All ten findings in `host-uninstall-is-complete` are settled across commits `a5d5e4d29`–`ab50a3313`. The
`XDG_STATE_HOME` vs. default-folder issue in `get-started/uninstall.md` is already tracked in
`website/docs-notes.d/uninstall-names-data-folders.md` for the docs refresh, and `farhelm uninstall` itself already
names every existing data folder in both its preview and completion output, so someone running uninstall sees both paths
immediately. Qualifying `kept_hooks_note` for a second Farhelm installation on the same account would clutter the
message for almost everyone over a rare dev-style setup where deleting the hook file is harmless anyway—the other
installation recreates it on its next consented launch. Adding a Trash/checkouts warning to uninstall (or to host
removal, which is outside this plan) adds boilerplate when neither operation deletes checkout files on disk.

#### What the user would still run into

- Until the next docs refresh applies the existing `website/docs-notes.d/` notes, the website uninstall guide lags
  behind the CLI output on `XDG_STATE_HOME`, leftover hook files, and closed tunnels. This is avoidable by refreshing
  docs sooner and small because the uninstaller itself states the paths at the moment you act.
- Custom `GROK_HOME` hook files, custom checkout/data locations, and the brief startup-race window with a hand-started
  supervisor remain accepted, small limits.

#### Doubts

None.

#### What changed

Nothing changed my mind. Member B's strongest point is that `get-started/uninstall.md` currently says to delete
`$XDG_STATE_HOME/farhelm` "instead" of the default folder, which could miss Finder-launched app data. However, checking
`website/docs-notes.d/uninstall-names-data-folders.md` confirms that exact issue is already captured for the docs
refresh, and the CLI itself now lists both existing folders before and after uninstall. Member B's other two
points—qualifying hook deletion for multi-install accounts and warning about trashed checkouts—add noise for rare or
non-destructive cases and conflict with keeping product text plain without every exception.

Option: A Confidence: confident Limits: small
