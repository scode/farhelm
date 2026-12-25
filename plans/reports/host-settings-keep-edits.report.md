### What this was about

Twelve review findings about Host settings, the Hosts panel and the messages about a host that needs attention. Most
were messages that said something untrue or gave advice that can't work. In two, an action was refused without telling
you where you were looking. The other three were a missing unsaved dot, an old address sent again, and a button that
took a click too early. They were found by reading the code; nobody reported them.

- **Permission help.** With "Run farhelm commands without asking" on, the text under "Manage sessions on this host
  without asking" still said that agents must ask.
- **Unsaved address.** Closing Host settings asked about an unsaved address or alias, but the sidebar showed no unsaved
  dot for that section.
- **Address saved without a change.** Pressing Save on an SSH address you hadn't edited sent the old address again. That
  could undo an earlier change that was still waiting for the host. Now it closes the field and sends nothing.
- **Zero hosts.** If the list of hosts couldn't be read at startup, the heading said there were 0. Now it shows no
  number.
- **Two entries for one machine.** If a new address led back to the computer Farhelm runs on, the advice was to remove
  that computer, which has no Remove. For a sandbox or container, removing it would have deleted it. Now the advice is
  to remove the new entry or change its address.
- **Advice for sandboxes and containers.** When one reported a changed, missing or duplicate host ID, the advice named
  an SSH destination, saved credentials or tunnels, which it doesn't have. Now it names only what that kind of host has:
  Adopt, Retry, and **Delete sandbox** or **Delete container**.
- **First connection.** If a new host connected while its settings were open, Credentials and Tunnels said that the host
  had been replaced.
- **Discard on Credentials.** A Discard button that had only just appeared could take a click meant for something else.
- **Closing right after a switch.** If you closed Host settings right after changing a permission, Tailscale or the icon
  and the change was then refused, only a line in Hosts said so.
- **Uninstall during a launch.** If a session started launching while the uninstall question was open, confirming closed
  the question as if the uninstall had begun. Only a line in Hosts said otherwise.
- **Waking a host.** If a launch woke a suspended host that then needed an update, a sign-in or a decision about its
  identity, the launcher said to wait for it to reconnect.
- **Session on an unreachable host.** The card over it said that the session was still running there, even if it had
  ended or its sandbox was being deleted.

During triage you decided to fix all twelve: each message with the smallest correction that makes it true, and a refused
action reported where the user acted. The Discard fix follows your decision to go with the council on stray input. For
two entries that share a machine, your decision was about this computer. The plan added sandboxes and containers,
because removing one deletes it. On 2026-12-24 you also approved the new wording of five rules. All twelve are fixed,
with the limits below.

### Things you should know

- **Closing Host settings can now take a moment.** If a permission, Tailscale or icon change is still being saved, the
  dialog stays open and closes by itself once the change is saved. For Tailscale that can take several seconds. If
  something else is unsaved, the dialog asks about that first. Clicking or typing anything else cancels the close. If
  the change is refused, the dialog shows it and scrolls to the reason. Saving an address, a folder, credentials or
  tunnels works as before: the dialog stays and you close it again. Holding the dialog, rather than posting a notice,
  was the plan's choice.
- **I also changed messages of the helm, although the plan said that only the desktop app changes.** When Farhelm
  refuses to set up or update a host because another entry already holds the same machine, it gave the same wrong advice
  as the app. Those messages now follow what each kind of host can do. When a session action is refused for that reason,
  the message now sends the user to Hosts instead. As your triage decision asked, the plan changes the rule about two
  entries for one machine, and leaving these messages would have made the new rule untrue for them (R-JWFRY). Changing
  them was my decision.
- **Other helm messages still name an SSH destination for sandboxes and containers.** They do so when a session action,
  a setup or an update is refused because the host's ID changed or is missing. The plan left them alone because it read
  the finding as being about the app's own words. The review queue already had an item for the session actions
  (`helm-refusal-names-destination-of-environments.md`). I brought it up to date, so that it now covers all of these
  messages and nothing that is fixed.
- **In one case Hosts gives no advice.** If this computer turns out to be the same machine as a sandbox or container
  entry, there is nothing safe to suggest: this computer can't be removed, and removing the other one deletes it. Hosts
  names the other entry and says no more. The plan decided this.
- **The launcher says only that a woken host may need you.** One sentence covers every such state and points to Hosts,
  which has the advice for each. An older host may be updating by itself at that moment, and then trying again a little
  later is enough. The plan chose this.
- **The card over a session on a missing sandbox still says that Farhelm keeps trying to reconnect.** If a sandbox was
  deleted outside Farhelm, the advice to delete its host stays in the small print below. Someone who overlooks it may
  wait for a sandbox that won't come back. You had asked to move the advice up if that was cheap. The plan judged that
  it isn't: the app gets it only as free text, so moving it would need a change in the helm.
- **I narrowed one of the five wordings you approved.** The rule about a host that reports a different ID said that
  Hosts and the session card word the choice by kind of host. It now says that only of the advice under a host's row in
  Hosts and on that card, because the helm messages described above, some of which Hosts shows too, still differ
  (R-NEN0F). The app's own advice follows the wording you approved.
- **I changed rules beyond what the plan listed.** Two got new text, one that the plan changes got an extra sentence,
  and one only moved. Apart from the help of **Resume host** in the first bullet, none of this changes what the app does
  beyond the fixes above.
  - The card over a session on a suspended host promises that the session will continue only for one that was running,
    waiting or idle when last seen. For any other it says just that the host is suspended (R-HBM0E). The old rule
    promised it for every session. The help of **Resume host** made the same promise, so I changed that too. For a
    stopped container it now says only that the host starts again.
  - A launch that wakes a host which then needs you ends at once and points to Hosts (R-6J06Y). That it ends at once is
    not new, but the rule didn't say it.
  - The rule for two entries that share a machine now also says what the messages about setup and Update ask for once
    the other entry is gone (R-JWFRY). The plan listed the rule, but not this sentence.
  - The rule about what Farhelm says when this computer's own supervisor isn't running moved to another spec file, word
    for word, so that reviews of the session card's code see it too (R-PJQMQ).

### Open questions and possible follow-ups

Nothing here needs a decision from you now.

- **The app's own Settings may have the scrolling problem I fixed in Host settings.** If the page is taller than the
  window and a switch far up is refused after you press Close, the dialog scrolls to it, but moving the focus in the
  same moment can scroll it away again. You then don't see why the dialog stayed open. A reviewer found this in Host
  settings. The code of Settings has the same pattern, but I didn't try it there. I left it because Settings isn't part
  of this plan. It would be a small fix, and it is recorded only here.

### The PRs

- [#6415](https://github.com/scode/farhelm/pull/6415/changes): the permission help, the unsaved dot, the unedited
  address, the zero hosts and the advice for two entries that share a machine.
- [#6416](https://github.com/scode/farhelm/pull/6416/changes): words the advice for a changed, missing or duplicate host
  ID, and the help of **Adopt**, by kind of host.
- [#6417](https://github.com/scode/farhelm/pull/6417/changes): Credentials and Tunnels say that a host connected for the
  first time, not that it was replaced.
- [#6418](https://github.com/scode/farhelm/pull/6418/changes): Discard on Credentials acts only once it has been on
  screen.
- [#6420](https://github.com/scode/farhelm/pull/6420/changes): closing Host settings waits for a switch or the icon to
  be saved.
- [#6422](https://github.com/scode/farhelm/pull/6422/changes): a dialog says when a launch stops a confirmed uninstall.
- [#6424](https://github.com/scode/farhelm/pull/6424/changes): the launcher points to **Hosts** when a woken host needs
  you.
- [#6426](https://github.com/scode/farhelm/pull/6426/changes): the card over a session on an unreachable host claims
  only what is known.

### Checks

Run now, on a Linux test machine:

- The app's tests of Hosts, Host settings, the launcher, Settings, the session list and the session view, and the helm's
  tests of host setup, session refusals and host identity: 3,590 passed on the final code
  (`cargo nextest run -p farhelm-gui -p farhelm-helm` over that selection, run b945d24e-4441-4a01-a293-bd72f0fbc632).
- The lint check with warnings as errors on the final code: clean
  (`cargo clippy -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings`).
- Each PR also compiles without the ones above it, tests included
  (`cargo check -p farhelm-helm -p farhelm-gui --tests`). That ran before the wording review's four small corrections.

Run now, on the development machine:

- The desktop app's reference pictures: all match on the final code (`scripts/check-gui-goldens.py`, run
  e1b3d815-1662-4234-9d62-127f61df59ea). The cards over an unavailable session changed as intended. I looked at the new
  pictures and published them.
- The source checks for formatting, changelog fragments, test delays, instruction files and the spec tree: clean
  (`cargo fmt`, `releasing/check-changelog.py format`, `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`,
  `scripts/spec-for check`).

Failed on the way: one test, a check of the scrolling after a refused close that I had extended to see whether a
reviewer's finding was real. It was, and I fixed it. A few earlier runs failed on mistakes in my own new tests, or did
not compile. All of that is covered by the final run.

Reused: nothing from before this plan.

Skipped:

- A real sandbox, container or remote host: none was used. The tests feed the app the host states that the helm would
  send.
- The end-to-end suite and the rest of the helm's tests: the tests above cover the changed behavior directly.

### Reviews

- Code review: one fresh reviewer per PR. All findings are fixed. The serious ones were in the last PR: some test code
  didn't compile, and the reference pictures hadn't been updated. The others included the scrolling problem named under
  Checks.
- Spec-compliance review: every PR was reviewed, then the whole stack. The findings were about messages that still
  contradicted a rule, mostly the helm's, and about rule text, tests and history entries that were missing. All are
  fixed. The review of the whole stack asked for one correction to a rule's wording, which I made. After that I changed
  only words: that one, the four from the wording review, and the PR numbers in the triage archive.
- Rules beyond what you approved: these are the ones named under "Things you should know". I judged that none had to go
  back to you, because they describe what the fixes you approved do, or what Farhelm already did.
- User-facing text review: six findings, four taken. Two make the new sentences clearer: the permission help, and the
  advice for a sandbox or container with a changed ID, which now says "choose Delete sandbox" and no longer calls that
  removing the host. The third corrects the advice after a first connection on Credentials, which still spoke of "the
  current host". The fourth is the help of **Resume host** for a stopped container. I left two. One asked for "will keep
  trying to reconnect", but the plan chose "keeps trying" so as not to promise anything. The other wanted to reword a
  helm refusal's opening, which is older and matches the messages around it.
