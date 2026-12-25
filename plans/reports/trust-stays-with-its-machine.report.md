## What this was about

A choice you make for one machine or one session should not carry over to something you didn't choose. The review queue
held four rare ways it could, and on 2026-12-24 you decided to close them all, each with its smallest fix:

- **Replace as guarded instead.** This answer copies the old session's settings, as its host listed them. Farhelm also
  saved them as your own last choice. So a wrapper command written by a remote host or an agent could become your
  default on every host. You decided to remember nothing from a copied session.
- **Container templates.** A launch template names its container host by the host's entry. After you accepted a new
  machine there, the template started containers on it without asking and gave it the recipe's credentials. You decided
  to disable such templates when a new machine is accepted.
- **Tailscale short names.** Farhelm also matched the hostname a machine reports for itself, and any machine can report
  any name. Another machine could make your host's name ambiguous, so that Farhelm refused to connect. If yours was
  gone, Farhelm could connect to the other one, trust it, and send it a password you typed. You decided to use
  Tailscale's own unique name.
- **Automatic folder trust.** With this on, an agent trusts every folder it starts in without asking, so a repository's
  own hooks and commands can run. Turning it off for an agent could be undone by a power loss shortly afterwards. You
  decided to save it the way other withdrawn permissions are saved.

All four problems were still there, and all four are fixed as you decided, with the limits listed further down:

- After Replace as guarded instead, the New session dialog offers the same remembered wrapper, permission mode and
  recent setups as before. Replace with…, where you review the settings yourself, still remembers them.
- After you accept a new machine for a container host, its templates say that their container host is unavailable until
  you pick one again. Its recent container setups are gone, and it is no longer remembered as the last container host.
- A short Tailscale name finds only the machine Tailscale gave that name. On a network where Tailscale gives no machine
  a name, as some self-hosted control servers do, the reported names work as before.
- Folder trust that shows as off stays off after a power loss. On a Mac the drive's own cache can still lose the last
  moments, a limit you accepted earlier for all such settings.

## Things you should know

- **Some Tailscale hosts stop connecting after the update.** This affects a host you added under a short name that its
  machine only reports for itself, for example because the machine was renamed in Tailscale, or because Tailscale added
  "-1" to a name that was taken. You accepted that such a host needs its address changed to the name Tailscale shows.
  The changelog note says so.
- **If such a host still holds containers or recipe images, its address can't be changed.** Farhelm refuses the change
  until they are cleaned up, and they can't be cleaned up while the host can't be reached. Its sessions keep running and
  nothing is deleted, but you can't get to them. Renaming a container host in Tailscale later has the same effect. If
  another machine has the saved name, Farhelm tries that machine instead. This plan stopped on that question, and the
  landing monitor answered it for you on 2026-12-25: keep the refusal, and have it name the way out. For a host saved as
  `dev`, the refusal now ends with: "If Farhelm can't reach this host because it has a different name in Tailscale,
  renaming it there to "dev" makes it reachable again once no other machine uses that name." That takes permission to
  rename machines there. Without it the host stays stuck, which the answer accepted. The rule that protects container
  hosts records the gap (`R-S6JK2`).
- **That sentence shows only when an address change is refused**, not when Farhelm refuses to remove the host or to
  change its Tailscale setting. It also shows on a network where Tailscale gives no machine a name. Renaming the machine
  may not help there, but Farhelm can't recognize such a network at that point.
- **The refusals that protect a container host are worded differently.** Farhelm shows one of two when you try to change
  such a host's address, remove it or change its Tailscale setting. The wording review suggested both changes. "this
  host runs environments that must be deleted first" became "This host still has a container to delete first" (or
  "containers"). The one about recipe images now ends with "Clean them up on this host first." When they show is
  unchanged.
- **A later plan will ease this.** On 2026-12-24 you decided that a container host's address may change once Farhelm has
  confirmed that the new address reaches the same machine and account. The `containers-leave-nothing-behind` plan builds
  that.
- **Templates are disabled only at the moment you accept a new machine.** Two cases are therefore not covered, and a
  template there still starts containers on the machine the host's entry now reaches, with the recipe's credentials and
  without asking. One is a container host without Farhelm installed: it never asks you to accept a new machine. The
  other is a new machine you accepted before this update. Check those templates yourself. The plan left both out of
  scope.
- **Reinstalling Farhelm on the same container host disables its templates too.** Farhelm can't tell a reinstall from a
  different machine, and you accept both the same way. Pick the container host again in each template.
- **Replace as guarded instead still remembers one thing: the folder.** The session's folder joins the folders Farhelm
  suggests for that host, as with a plain Replace. Your decision said "Remember nothing from a copied session". I read
  it as covering the wrapper, the permission mode and recent setups, because the plan's detailed rule text names only
  those, and I worded the rule to match. If you meant the folder too, that is a small follow-up, and plain Replace
  should then change with it.
- **A wrapper saved by an earlier version stays** until you launch that agent with another wrapper or none. If you have
  used Replace as guarded instead on a session from a remote host, check the wrapper that the New session dialog offers
  for that agent. The plan left settings that were already saved out of scope.
- **One extra test.** The test that checks how withdrawn permissions are saved now also covers consent to agent hook
  setup, which the rule named but the test had missed. That code was already right. The PRs also hold a few small text
  cleanups in the rules, none of which changes what a rule asks for.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **The `containers-leave-nothing-behind` plan needs a small update before it runs.** It was written before this plan
  changed the refusals. It should also replace the new sentence about renaming, its tests and the recorded gap, and drop
  its step that shortens the refusal about recipe images, which is already done in other words. I couldn't do this
  because an executor may not edit plans. I recommend adding it to that plan; otherwise its executor has to notice it.
- **The app doesn't say that accepting a new machine disables its container templates.** The help of the action that
  accepts it and the notice on the host name only the permissions, credentials and tunnels that are reset. The Manage
  hosts docs page leaves it out too. I left the app's text because the plan called for no new wording, and the docs page
  because code changes don't edit docs pages. I recommend adding a few words to the app's two texts in a small
  follow-up, since you otherwise first learn of it when a template refuses to start. The next docs refresh can pick up
  the page from the changelog note.
- **A template that was open while you accepted the new machine can still end up pointing at it.** If a container
  template is open in the editor when you accept a new machine for its host, saving it afterwards restores the host
  choice. The template then starts containers on the new machine without asking, with the recipe's credentials. Undoing
  a template's delete does the same if you accepted the machine in the roughly ten seconds that Undo is offered. I left
  this because the plan put open dialogs out of scope, and closing it needs a mechanism of its own for an unusual order
  of steps. I recommend leaving it.
- **A machine shared from another tailnet can still take or block a short name.** Tailscale gives it a name of its own,
  which can start with the same word as yours. While both are in your tailnet, Farhelm refuses the short name and asks
  for another name or IP. If yours has left the tailnet, the short name finds the shared machine, and Farhelm connects
  to it and could send it a password you type. Adding the host by its full Tailscale name or IP avoids both. This was so
  before. I left it because your decision covers only names that machines report for themselves.
- **One written rule is less exact than the code.** It says that any change to the host list may be lost in a power
  loss. Changes that withdraw a permission, and removing a host, are in fact saved so that they survive one, as another
  rule says (`R-10W5P`, `R-7D4YH`). The behavior is right. I left the text because it was so before this plan and is
  outside the rules it was asked to change.

## The PRs

- #6147: Replace as guarded instead no longer changes your defaults.
- #6156: container templates are disabled, and recent setups forgotten, when a host becomes a new machine.
- #6157: short Tailscale names match only assigned names.
- #6160: turning off folder trust survives a power loss.

## Checks

Run, all on Linux, the tests through the test recorder:

- The Replace, remembered-settings and launcher request tests of the helm and the app, on #6147: 330 passed (run
  `1e653846-01a9-413f-807a-e1b2798b4193`).
- The adoption, template, container setup, configuration import and live-update tests on #6156: 251 passed (run
  `6ed8c654-a5fc-4dce-b5e3-de772152d376`). An earlier run had one failure in a new test, whose setup didn't register the
  host it added (run `8a7bc3b7-816c-49cf-9442-5687be51ca37`). I fixed the test; the product code was not involved.
- The Tailscale, trust, checkout settings and adoption tests at the top of the stack: 147 passed (run
  `2ad6c29c-62d5-4310-9209-4f304fde733e`), and after the last test change 129 passed (run
  `15442e9f-257a-4d72-b38a-0ca7eb5f5df0`).
- After the question about unreachable container hosts was answered, the stack moved onto a newer main, which left each
  PR's own change as it was. The container host, Tailscale, adoption, Replace, trust and launcher request tests then ran
  again at the top of the stack: 293 passed (run `df60b425-eda6-4776-b175-738f96ff0807`).
- After the wording review the stack moved onto a newer main once more, again without changing a PR's own change. With
  the new wording in, the same areas ran again at the top of the stack. The helm and the shared types: 461 passed (run
  `f83fe164-5cbb-477d-b01c-8409d525980c`), with
  `cargo nextest run --locked -p farhelm-helm -p farhelm-proto -E 'test(/podman/) | test(/tailscale/) | test(/adopt/) | test(/template/) | test(/replace/) | test(/trust/) | test(/config_bundle/) | test(/retarget/) | test(/remember/) | test(/session_requests/)'`.
  The app: 575 passed (run `55b3d139-a168-4f13-a2b6-050309e4b5d0`), with
  `cargo nextest run --locked -p farhelm-gui -E 'test(/replace/) | test(/request_tests/) | test(/guarded/) | test(/hosts::/)'`.
- Clippy with warnings denied for the helm, the app and the shared types; the spec, changelog format and test delay
  checks, all on the final code.

After the first two runs, only comments, rule texts and changelog notes changed in those two PRs.

Skipped:

- The end-to-end, installer and desktop rendering suites. No screen layout, message to a host, database layout or
  installer step changed. The only visible text that changed is the refusals described above, and the tests that ran
  check their exact words.
- A real power loss, and a real Tailscale network. The tests check the write setting that protects against the first,
  and use made-up status data in Tailscale's format for the second.

## Review gate

- One independent code review per PR (Opus, high effort). #6147 had three small findings and #6156 three, all in tests
  or comments; the most useful was a new test that could not have caught the mistake it described. #6157 had none, and
  its addition after the question was answered had four small ones in tests, comments and the changelog note. #6160 had
  one wording fix in a test. All are fixed.
- Spec-compliance review per PR. #6147 and #6156 were reviewed, then verified through a second review of the changes.
  #6157 was reviewed, then corrected locally (its changelog note). #6160 was reviewed clean.
- Spec-compliance review of the whole stack: two text fixes, and the finding that became the question about container
  hosts. The change after the answer had a second review of its own, and was reviewed clean. The wording changes after
  that were checked by the executor alone: they change no rule, and no new rule applies to them.
- Review of in-app wording: required to run on Gemini 4 Neon, which was signed out where this plan ran then, so the
  landing monitor ran it over the whole stack and sent back three findings. All three were taken word for word: the new
  sentence and the two older refusals it follows.
