### What this was about

The session launcher could start an agent in a folder you hadn't chosen, or say things about folders and templates that
weren't true. The reviews had found eleven such cases, and during triage on 2026-12-24 you decided to fix all of them.
All were found by reading the code, and none is known to have happened to anyone. They fall into four groups:

- **A folder could end up on another machine.** A host entry in Farhelm can start connecting to a different machine, for
  example after its address changes. Farhelm then refuses to launch in a recent folder, because the same path there may
  hold other work. That refusal was missing in three cases: after looking at Managed checkout and switching back, after
  clicking a recent folder in the instant the host changed, and for a folder set by a template that also names its host.
- **Your folder was lost.** Choosing New container or New sandbox and going back to an existing host left the folder at
  `~`, also when you had typed one. The agent then started in the home directory.
- **The folder field misled you.** A red mark from a refused launch stayed after a reconnect, even when the folder was
  fine. After a template set the folder, or Undo on the notice about raised approvals put the old one back, the list
  showed only the folders matching your earlier text. And New's folder and Replace with's name hid invisible and
  direction-changing characters.
- **Templates saved what you didn't mean, or could never work.** The template editor saved a new sandbox or container
  without a recipe, or with a folder other than its home. Every launch from those was refused. Save as template offered
  a clone's name with the number Farhelm had added (`fix-clone-2`), so later sessions became `fix-clone-2-2`. It also
  ticked Approvals after you cloned a command session and picked an agent, although nobody had chosen an approvals
  level.

All eleven are fixed the way you decided. The seven rules whose new wording you approved are in, word for word. Six more
were reworded as the plan proposed, to match the fixes: five about which folder shows after a new sandbox or container,
and one saying that a template can't save a new sandbox or container without a recipe.

### Things you should know

- **The folder-list fix is at the size limit you set.** You asked to see that fix again if it went over about 100 lines.
  It adds 105 and removes 10, and 70 of the added lines are its test. I read that as within "about 100" and didn't stop.
  (#6226)
- **Going back to an existing host brings back the folder you had.** If you pick a different host on the way, a folder
  you hadn't typed or picked is replaced by that host's usual one, as with any host change. If the launcher opened on a
  new sandbox or container, for example for Clone of a sandbox session, there is no folder to bring back, so the host's
  usual folder loads and not the path from inside the old sandbox. One case is unchanged: if Farhelm can't tell which
  sandbox or container a session came from, Clone opens on an existing host and still shows the session's old folder.
- **One small change goes beyond what the reviews found.** If you choose Managed checkout in New before the host's
  recent folders have loaded and then go back to Folder, you now get the host's usual folder. It stayed at `~` before.
  This was the planner's choice: it follows from the same fix, and keeping the old behavior here would have needed a
  special case (R-6F4V1).
- **The machine check is limited to a template that names both the host and the folder.** A template with only a folder,
  or a folder and a host from two templates, starts wherever the form points, as before. The plan left these out because
  such templates never said which machine the folder was on.
- **Choosing the host yourself still ends the machine check**, for a recent folder as well as a template's, also when
  you do it to leave a new sandbox or container. That is the existing rule: picking the host again means you accept what
  it now connects to (R-EJQPF).
- **After a reconnect, the folder's red mark returns only if the folder is missing or isn't a folder.** For a folder you
  have no access to, it stays off until a launch is refused again. The refusal beside Launch stays until you change the
  form or press Launch again.
- **Hidden characters stay spelled out, for example as `<U+200B>`, while you edit**, as you decided. That spelling,
  typed by hand into New's folder or Replace with's name, now stands for the character. New's own session name isn't
  covered and still shows its text as it is, so a hidden character that you paste there, or that a template puts there,
  stays invisible.
- **Templates you already saved are not changed.** One without a recipe, or with a folder other than the new sandbox's
  or container's home, is still listed and can be exported or deleted with Undo, but launching from it is still refused.
  If you edit it, you have to fix that before you can save. One that stored an approvals level nobody chose, or a
  clone's numbered name, keeps it until you edit it.
- **Save as template starts with Approvals ticked after Clone or Restart with of an agent session**, if that session
  recorded an approvals level. You decided this for Clone, and the rule wording you approved includes Restart with.
  Switching to an agent that doesn't keep that level clears the tick. A session that recorded none starts unticked.

### Open questions and possible follow-ups

Nothing here blocks approval. The first item is worth a small follow-up if you want the rule to hold everywhere.

- **New's own session name can still hide characters.** You can paste one in, or a template can set one without you
  seeing it. The template editor now refuses most of them in a session name, but not in templates saved before that
  check, and not a few that it allows, such as the invisible characters that pick a symbol's style. An existing rule
  says that text from elsewhere is shown with such characters visible (R-07RYQ). The gap was there before. The plan left
  it out because the finding was only about New's folder and Replace with's name. The same kind of change should close
  it.
- **The website's pages don't mention the new refusals or that the folder comes back.** Nothing on them is wrong now. I
  left them alone because code plans don't edit the docs pages. The next docs refresh can add both.

### The PRs

- [#6222](https://github.com/scode/farhelm/pull/6222/changes): keeps a recent folder tied to the machine that offered
  it.
- [#6223](https://github.com/scode/farhelm/pull/6223/changes): does the same for a folder from a template that names its
  host.
- [#6224](https://github.com/scode/farhelm/pull/6224/changes): brings the folder back after leaving a new sandbox or
  container.
- [#6225](https://github.com/scode/farhelm/pull/6225/changes): removes a refusal's folder mark when the host reconnects.
- [#6226](https://github.com/scode/farhelm/pull/6226/changes): shows the whole folder list after a template sets the
  folder or Undo on the notice about raised approvals restores it.
- [#6227](https://github.com/scode/farhelm/pull/6227/changes): shows hidden characters in New's folder and Replace
  with's name.
- [#6228](https://github.com/scode/farhelm/pull/6228/changes): refuses to save a template for a new sandbox or container
  without a recipe or with a folder other than its home, and saves a clone's name without its number.
- [#6229](https://github.com/scode/farhelm/pull/6229/changes): ticks Approvals only for an approvals level somebody
  chose.

### Checks

Run now, on the final code, on a Linux test machine:

- All launcher and template tests of the desktop app: 1,183 passed
  (`cargo nextest run -p farhelm-gui -E 'test(launcher) or test(templates)'`, run 0eab3778-7bc0-4edc-b061-31b2457a78bf).
- The lint check of the desktop app with warnings as errors: clean
  (`cargo clippy -p farhelm-gui --all-targets -- -D warnings`).

Run now, on the development machine:

- The source checks for formatting, changelog fragments, test delays, instruction files and the spec tree: clean
  (`cargo fmt`, `dprint`, `releasing/check-changelog.py format`, `scripts/check-test-sleeps.py`,
  `scripts/check-agents-md.py`, `scripts/spec-for check`).

Reused, from earlier in this run:

- All of the desktop app's tests: 5,371 passed (`cargo nextest run -p farhelm-gui`, run
  e0bc9604-ce22-43da-9a09-fbaabe44dca8, at revision e2dccf24). The 19 tests it skips are benchmarks and tools that run
  on their own. After it, one condition in the launcher, the wording of one refusal, and the tests for both changed. The
  launcher and template run above covers all of these. The rest was comments and specs.
- The desktop app's screenshot comparison: no differences (`scripts/check-gui-goldens.py`, run
  5ccf0480-c884-40ea-94c5-4987cc87bfaa, at revision e2dccf24). The later changes don't affect it: none of the compared
  screenshots shows the reworded refusal.

Two earlier runs each had one failure, both in tests this plan had just written or changed (runs
db85dafc-53aa-4469-9ae1-c19cfcf3d5f0 and 9745cfed-499d-4e2b-884f-3c4e65cf231c). One test started from a session of the
wrong kind, and the other answered two requests in the wrong order. Both were mistakes in the tests and are fixed.

Skipped:

- The other packages' tests: no code outside the desktop app changed.
- Trying it by hand in the running app, and any Mac: the tests already drive the real launcher and template editor, in
  the app's test environment. The change of machine behind a host entry is simulated there, not done with two real ones.

### Reviews

- Code review: one fresh reviewer per PR. None found a product bug. All of their findings were small, mostly about tests
  and comments, and are fixed.
- Spec-compliance review: every PR had one, and then the whole stack. The review of #6226 found one real gap: if you
  pressed Undo on the notice about raised approvals while New container was chosen, the list could still be filtered
  afterwards. That is fixed and tested, and a second review of the fix was clean. The other findings were wording,
  missing test references and line wrapping, which I corrected and checked myself. Nothing needed your approval beyond
  what the plan had.
- User-facing text review: two findings, one applied. The refusal of a folder now names the new sandbox or container and
  says "home folder", as the launcher does. The reviewer also proposed separate words for the editor's missing-recipe
  refusal. I kept the shared sentence ("Choose a recipe to save the new sandbox in the template."), because you had
  decided that both places use the same words.

### Landing

#### What else landed

This plan landed last in its round, after `card-presses-hit-their-target` (#6184, #6192 and #6219), about approval cards
that move and screen readers, and `deletes-finish-or-say-why` (#6208 to #6216), about deletes, stops and failed starts
that don't go to plan. Neither touches the launcher or the templates.

Main had also gained work since this plan was built. These changes meet it:

- **A launch form now waits for you when its launch fails, one per session** (#6178). It changed the same two places in
  the launcher as this plan, and I put them together by hand (#6225 and #6227). The two fit: a waiting form remembers
  which machine a recent folder, or the folder of a template that names its host, came from. If the host reconnects
  meanwhile, the red mark on the folder goes away and the folder is checked again. If the host entry has become another
  machine, a launch in such a folder is refused until you choose the host or folder again.
- **A container template is switched off when its host becomes another machine** (#6156). You can still open such a
  template in the editor and give it a new host. This plan's new checks in the editor don't get in the way of that.
- **Saved defaults and folder trust** (#6147 and #6160) work as main has them. This plan changes neither which choices
  become your defaults nor which folders are trusted.

The rest doesn't affect this plan: chat answers (#6172 and #6173), failed restarts (#6140, #6154 and #6163), deletes
that spare what you use (#6164 to #6166), menus, bulk actions and links (#6175 to #6177 and #6179), names on Tailscale
(#6157), and restored backups (#6181 to #6183). What remains were plans and review findings (#6139, #6191, #6193, #6195,
#6230 and #6232).

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no new bug, nothing to correct, and nothing that needs a decision from you. One
small gap that was there before is under the leftovers. One of them also checked the two places that I put together by
hand, and both are right. I made no fix to this plan.

#### What changed in the report

- The report's tests, its lint check and its comparison of the reference pictures are from before the rebase onto a
  newer main, which had changed the launcher too. The results below are from after it.

#### Leftovers

The executor's two follow-ups still stand, with the reasons given in the report: New's own session name can still hide
characters, and the website's pages don't mention the new refusals or that the folder comes back.

From the landing's reviewers. I left both alone:

- **Approvals can start unticked in Save as template although you chose the level shown.** On Codex, you press Guarded
  by hand, which is also Codex's default, then switch to Claude, which shows Guarded as well. Save as template then
  opens with Approvals unticked, where it was ticked before this plan. You can still tick it. I left it because it
  follows from an existing rule: a level that equals the old agent's default doesn't carry over to the new agent, so
  Claude's Guarded is its default and not your choice (R-8RFZD).
- **In one instant, a recent setup or a search result can still tie its folder to the wrong machine.** The host entry
  has to become another machine just as you click, and that machine's history has to hold the same entry. This plan
  closed that gap for the list of recent folders. For the other two it was there before. I left it because it needs an
  exact match within an instant, and the plan left search out on purpose.

#### Checks

Checks run now, on the three plans of this round together. What lands is the content of commit 4f312688, on the newest
main. Merging gives the commits new ids.

The tests ran on commit 2c15e5de, which has all three plans on a slightly older main. After it, the landing corrected
the wording of one product rule and of the detailed rule behind it, one draft changelog entry and two comments, and main
gained only plans, review findings, triage decisions, TODO entries and a design note. No code that runs has changed
since, so the results still count.

On the test worker (Linux on arm64); nothing failed:

- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings`.
- The unit tests of the desktop app and of the terminal's data model,
  `cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib`; 5455 passed, and the 19 others are ignored by
  design (run 494cfc4a-35c6-47a4-8029-3b6988501b4b).
- The tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
  36f260d6-b359-4ba7-8d20-8eff59467a29).
- The unit tests of the helm, the supervisor, the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm --lib --bins`;
  5424 passed, and the 15 others are ignored by design (run e3171453-81c4-4592-8034-a42fffd2432f).
- 406 end-to-end tests of attachments, new sessions, restarts, chat sessions, starting and stopping, terminals that
  outlive the supervisor, and duplicate hosts (run 77bc195c-8447-4b5e-8802-b4ba30db3bb3). One of them skipped the part
  that needs zsh.
- On 4f312688, the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`: 48 of
  49 steps of the first passed, and the step that pastes is always skipped on Linux (run
  2376423f-e98e-43cc-b3d6-a11116ad5ff2); the second, which starts, updates and ends the app, passed (run
  bd862f5c-93c8-4c40-b5ed-89ab8710d5eb).

On a rented cloud machine (Linux on x86_64); all passed:

- 150 end-to-end tests of containers, Podman, sessions that agents start, terminal tabs, uploads, new sessions, restarts
  and stops (run 3764b751-e9ad-4a29-ae7c-d79ed09f70e3).
- The tests of Farhelm's patches to its UI library, among them the new one for a screen reader's press,
  `cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support` with the seven tests that
  `.agents/validation.md` names (run 80eb1af1-3148-4e01-ab22-235d37966834). A first try did not start, because I gave
  the recorder a wrong option.
- The test that stops real Podman containers,
  `cargo nextest run --locked -p farhelm --test e2e --run-ignored only -E 'test(/^scoped_podman_real::/)'` (run
  b735d9c5-5e3e-48fd-a448-1030b4f47259, on 4f312688).

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on 2c15e5de; nothing differs (run
  9a25fa81-3854-4d0f-bbd2-d94fcd3103fa).
- These passed on 4f312688: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format` and
  `python3 -B scripts/todo-picker.py check`. `python -B scripts/check-test-sleeps.py`, with the isolated interpreter,
  passed after the last change to a test file. `python3 -B scripts/check-gui-lints.py` and
  `python3 -B scripts/test-gui-agent.py` passed on 2c15e5de.
- `dprint check` (Markdown formatting) passed on the Markdown files that the plans change, except three that fail on
  main too: the archive of triage decisions and the two lists of the repository's checks.

Skipped:

- A real screen reader. The tests send the app the request that one sends.
- Trying the changed cards, notices and launcher by hand in the running app. The tests draw the real ones, in a
  simulated window.
- A real sandbox from a paid provider that is still being set up when its session is deleted, because it costs money.
  The tests use a stand-in.
- Two real machines behind one host entry. The tests simulate the change.
- The three tests that install or uninstall a real Farhelm. They skipped themselves and count as passed, because the
  built program wasn't where they look for it. The plans don't change installing or uninstalling.
- The rest of the end-to-end tests. The plans don't change what they cover.
- Anything on a Mac, because none was available. That matters most for the end of a failed start in
  `deletes-finish-or-say-why`, which is mainly about Macs. Most of its tests turn off systemd, as on a Mac.
- On-demand CI. Landing does not require it.
