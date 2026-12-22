# Build from the session launcher

## What this was about

New sandbox in the session launcher disabled a recipe that had no Tensorlake snapshot and said only "No snapshot yet".
You had to know that the build is in Settings → Recipes and leave the launcher to find it. Then, once a snapshot was
built, the first launch could still wait about a minute, because Farhelm prepares the snapshot for sessions first. The
progress message cut that explanation off.

You decided to allow an explicit, billed Build and Retry in New sandbox, to keep the draft throughout, and to show the
preparation as its own step with elapsed time and a reason. This plan does that.

- Each recipe without a snapshot that Tensorlake can run now has a **Build snapshot** or **Retry** button in New
  sandbox, with the billing warning and the same progress and errors as Settings. If Farhelm's SSH key is missing, the
  launcher says so and has a button that opens Settings over your draft. As before, New sandbox appears in the host menu
  only once an API key is saved.
- Only that button builds. Launch, Enter, templates, Clone and agent requests never do. When the build finishes, the
  recipe can be chosen, but the launcher does not choose it or launch for you. Closing the launcher does not stop the
  build.
- If Settings finishes a build while the launcher still offers one, pressing Build uses the finished snapshot instead of
  paying for another. The helm checks this when the request arrives.
- Before a launch that will probably prepare the snapshot first, New sandbox says so, including the billed temporary
  sandbox it uses. During the launch, the progress message shows the step, elapsed time and the full reason. It also
  shows the latest message, limited to two lines on screen.

## Things you should know

- Settings → Recipes changed too. Without a readable Farhelm SSH key, its Build, Rebuild and Retry buttons are now
  disabled, with a note that names the key. Before, you could press them and the helm refused.
- The note before a launch is an estimate. Farhelm prepares a snapshot on first use, after a rebuild or a Farhelm
  update, and when the last preparation is more than 24 hours old. Another launch can finish the preparation first, so
  the wait may not happen. And if the 24 hours ran out only moments ago, the launch can prepare again without the note.
- That note takes room in New sandbox. When it shows, the command that registers the SSH key sits lower, and you may
  have to scroll to reach it.
- If a recipe is edited after New sandbox drew it, pressing Build there builds the edited recipe. The plan asked the
  helm to check the "shown recipe" when a build request arrives. I took that to mean the recipe's name, not the exact
  definition on screen. Refusing a build when the definition has changed is a possible follow-up if you want it.
- Rebuild can be skipped in one rare case. If you press Rebuild in the instant after one build finishes, while a second
  Build press is still finding that out, you get the snapshot finished seconds ago instead of a new one. Nothing extra
  is billed, and pressing Rebuild again works. I left this because the window is very short and closing it would
  complicate how presses join a running build.
- Container launches use the same progress message, so it now also shows the latest line of a container image build.
- No real sandbox was built or launched for this plan, since it excludes provider spending. The tests use a fake helm
  and a fake Tensorlake.

## Open questions and possible follow-ups

- **Add host can still pay twice.** If you create a sandbox host while another build of the same recipe is just
  finishing, Add host can rebuild the snapshot that build made. It did this before the plan. The check added here looks
  like the whole fix, but I left it out because this plan covers only the launcher and Settings.
- **One docs page is out of date.** The Tensorlake guide says to build in Settings → Recipes before starting a sandbox
  session, and does not mention the launcher's button. Code plans may not edit docs pages, so this waits for the next
  docs refresh.

What this step taught us about the wider effort, bringing disposable environments and Tensorlake to v1:

- **Tracking whether a recipe is ready separately for Tensorlake and for each container host** held up. The launcher
  could decide what to offer from what the helm already reports about each recipe, without a new kind of status.
- **Creating and launching** now cover the case that was a dead end: a first recipe with no snapshot. What is still weak
  is SSH key registration. New sandbox shows the command that registers the key, but Farhelm cannot check that you ran
  it. If you did not, you find out when a paid build fails to connect to its temporary sandbox.
- **Which agents a recipe has** is still open, and nothing here answers it. The launcher offers every agent whatever the
  recipe installs. It could show which agents Farhelm installed. Installing a missing one needs your decision on trust
  and cost.

I suggest finishing the queued recipe maintenance plan (display labels, deleting and shrinking recipes) and then
planning only Wave 3, the launcher polish, as two plans: one for the launcher's layout and one for how templates choose
where to run. Matching the offered agents to the recipe is the one piece of the current wave with no plan. I would keep
it out of that sitting until you have decided on trust and cost. Wave 4 is the Settings rework and setup wizard. Before
planning it, try the route from the launcher to key registration, because that is the step this work could not make
safer. I see no reason to stop or change direction.

## PRs

- [#5901](https://github.com/scode/farhelm/pull/5901/changes) lets a build request ask for a missing snapshot only.
- [#5904](https://github.com/scode/farhelm/pull/5904/changes) offers Build snapshot and Retry in New sandbox.
- [#5905](https://github.com/scode/farhelm/pull/5905/changes) explains a snapshot's preparation before and during
  launch.

## Checks run, reused and skipped

All test runs were recorded on Linux with four nextest slots and no retries. The final code is `d92a9594`.

Run on the final code:

- `cargo nextest run -p farhelm-gui -p farhelm-helm --lib`, filtered to recipe settings, launcher builds, sandbox and
  container launches, the helm's recipe catalog, snapshot builds and sandbox provisioning: 377 passed (run
  `ccb9620c-c626-45fa-9fb3-b2a6af065701`).
- `cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings` passed.
- `python3 scripts/check-gui-goldens.py`, the full screenshot comparison: passed (run
  `d5722028-c5a8-4280-a0a0-1614061e990d`). The stack adds or changes four scenes, each in both themes: the build rows,
  New sandbox with a managed checkout, the progress message, and the message shown while a host resumes. I looked at all
  eight pictures.
- Formatting, `dprint` on the changed Markdown, the test delay check, `python3 -B scripts/spec-for check` (no errors),
  the changelog format, the TODO assignments and the instruction file check passed.

Reused:

- Every launcher, Settings and template test, 1,446 in all, passed at `c48b5739` (run
  `87a3f899-5c9c-4b44-91db-eb782d510ebd`). After that only three pieces of wording changed. The final run covers them.
- The hosts and window layer tests, part of 1,897 that passed at `9c0685de` (run
  `b4c58882-60a1-4b3d-806d-f98d030c5f13`). Nothing they use changed afterward.

Six earlier recorded runs failed, none because of a fault in the app, and are kept:

- Three each had a mistake in a test this plan was writing (runs `59cba636-ec4f-4db5-afce-9710281fed29`,
  `6cb0e135-948b-46c6-b7ed-5c8c14947eba` and `12eed01c-13e5-498a-9030-d0f09308f1bc`).
- Two failed an existing test, because the new note pushed the key registration command out of the test's window (runs
  `d19c6fe3-53e3-4778-aed6-3cb87e22bc18` and `c359f197-de90-48a0-95be-9babf8d2eb8d`). The test now scrolls to it.
- One was a screenshot comparison that differed in six pictures (run `cbe35126-2976-41e1-a5f7-8500ed7ba571`). Two were
  the intended New sandbox change. The other four showed Settings → Recipes with its buttons disabled, because the test
  data had no SSH key. With a key in the data they match the old pictures again.

Skipped:

- The rest of the workspace and the end-to-end tests. The supervisor and its protocol did not change, and the build
  request is tested against the helm's real routes.
- A real Tensorlake sandbox, which the plan excludes because it costs money.
- A macOS run. Nothing here is specific to macOS, but nobody has looked at the new rows on a Mac.

## Review gate

- **Code review.** Opus 5.5 at high effort reviewed each PR. It found no correctness bug in the main paths. Its findings
  were fixed, except one that is documented as a known gap: the Rebuild case under "Things you should know".
- **Spec review.** Reviewed, verified by a delta review, then corrected locally. Reviews of the PRs caught one real
  problem before it was pushed: a Build press in Settings that arrived just as another build finished could still have
  paid for a rebuild. The review of the whole stack found two small ones. The launcher hid an earlier refusal while a
  build ran, though Settings showed it. And when the check after closing Settings failed, the launcher kept asking for a
  key you might just have made. The delta review of those fixes caught a possible crash in one of them, which I removed.
- **One rule addition you did not approve in advance.** The rule about the note beside the destination (R-CTE70) now
  covers the preparation note, since the plan asked for that explanation but listed no rule for it. The reviewers agreed
  it needed no decision from you.
- **Wording review.** Gemini 4 Neon at high effort suggested three fixes, all applied: a clearer "no built snapshot"
  refusal, a simpler out-of-date notice, and no doubled periods when a screen reader reads a build's status.

### Landing

#### What else landed

This was the only plan in its round. Since it branched, main had gained voice prompts and readable replies in direct
Antigravity sessions (#5897, #5896, #5898) and trailing-review records (#5903). The rebase onto them applied without
conflicts and left the plan's changes as delivered. While the checks ran, main also gained Mac test tooling for releases
(#5906 to #5910) and two TODO entries about direct sessions (#5911). None of this interacts with the plan. The new TODO
entries sat next to the one this plan removes, which made a text conflict in `TODO.md`. The landing kept both new
entries and removed the finished one.

#### The landing's reviews

The spec review ran again on the rebased stack, in three parts, because main had gained code. All three parts were
clean. A separate review read the plan's code against what main gained. It found no interaction and nothing that should
hold the landing. It raised three small points: one is the first fix below, and the other two are under "Left for
later".

#### Fixes the landing made

Nothing in the app changed. Both fixes are code comments and were closed without another review.

- One comment still said the launcher reads the Tensorlake account once. It now says the launcher reads it again when
  Settings closes.
- One comment promised that opening the launcher never clears an earlier error. It now names the exception, which is the
  second item below.

#### Left for later

- **Keyboard focus can move to another recipe's Build button.** Say two recipes in New sandbox have no snapshot, and you
  build the first one from the keyboard. When it finishes, its button disappears and focus moves to the closest
  remaining control. That is probably the other recipe's Build button, though nobody has tried it in the running app. If
  you then press Enter or Space without looking, you start a second billed build. The landing monitor left this because
  moving to the closest control is Farhelm's normal rule for dialogs (R-KR9GC). The rule allows named exceptions, and
  the launcher already has one, but where focus should go here is a design choice. A small follow-up could send focus to
  **Open Settings → Recipes** instead.
- **An earlier error can disappear in a rare case.** Say a recipe shows an error from a refused build, a container image
  of the same recipe is rebuilding, and you open the launcher while the helm cannot read its recipe status. When the
  status comes back, the error is cleared although no new build started. Only the message is lost. The landing monitor
  left this because it is rare and harmless, and a fix would change behavior that had already been reviewed and tested.

The executor's follow-ups in the report still stand, for the reasons given there: Add host can pay for a second build,
the Tensorlake docs page does not mention the launcher's Build button, and the helm could refuse a build when the recipe
was edited after New sandbox drew it, if you want that.

#### Checks

Checks run now, on Linux, on the plan's rebased code (commit 6d180dc3), which sat on main as it was before #5906 to
#5911. What landed differs from that commit only in two code comments, a `TODO.md` conflict, and the unrelated changes
to main described above. After the comment fix, `cargo fmt --all --check` and the spec check ran again. After the
`TODO.md` conflict, `dprint check TODO.md`, the TODO assignment check and the spec check ran again. All passed.

- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`: 4783 passed and 4 were skipped
  (run aa2f4c29-5dd3-476c-911e-9e4a7dba7388).
- The whole protocol, helm client and helm library suites,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-helm-client -p farhelm-helm --lib`: 2816 passed and 3 were
  skipped (run 47db3554-0a97-4a54-8104-eb81368aa71e).
- The full screenshot comparison, `python3 scripts/check-gui-goldens.py`, passed (run
  b7ecc59b-726d-4411-adac-e1ad53c638c4). The landing monitor looked at each of the four new or changed scenes in one
  theme and found nothing wrong.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter (319 delays, none
  without a reason), `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py` and
  `dprint check` on the changed Markdown files passed.

The skipped tests are ignored by design: screenshot helpers, fixture and image writers, and tests that need a remote
Mac.

Reused: nothing. The full suites replace the executor's narrower runs.

Skipped:

- The supervisor's own tests and the end-to-end tests. This plan does not change the supervisor or how it talks to the
  helm.
- A real Tensorlake sandbox, because it costs money and the plan excludes it.
- A macOS run. Nobody has looked at the new rows on a Mac yet.
- On-demand CI. Landing does not require it.
