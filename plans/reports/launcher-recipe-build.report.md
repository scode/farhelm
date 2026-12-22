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
