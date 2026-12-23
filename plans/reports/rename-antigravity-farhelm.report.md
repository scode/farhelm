### What this was about

Farhelm offers Antigravity in two ways. One runs Antigravity's own terminal interface. The other is experimental:
Farhelm draws the conversation itself. The second was called Antigravity (ACP), after the protocol it uses, which says
nothing to someone choosing an agent.

You asked for it to be called Antigravity (Farhelm), with the experimental marking, the command-line name and saved
sessions left alone. At planning you also chose new wording for two texts that named Antigravity although any later
experimental agent would show them too: the notice at the top of such a session, and the hover help of its Agent tab.

### Things you should know

- The new name is used everywhere the app, or command output meant for people, names this agent: the session launcher,
  Settings, the session list, error messages and `farhelm agent instructions`. Commands still take
  `--agent antigravity-acp`. Saved launches, templates and running sessions are unaffected, and hosts running an older
  Farhelm keep working with an updated one, and the other way round.
- The notice now says "Experimental: Farhelm renders this session directly instead of in a terminal. Behavior may still
  change." It used to say "this Antigravity (ACP) session". The tab's hover help says "Show the session's agent view
  (experimental)" instead of "Show the session's Antigravity (ACP) view (experimental)". Both are the words you chose.
- One visible change wasn't in the plan. The longer name didn't fit the list of sections in Settings and showed as
  "Antigravity (Far…", which hides the part that tells the two Antigravity agents apart. I made that list 200 pixels
  wide instead of 178. Host settings uses the same width, so its list is wider too. The pages beside the lists are 22
  pixels narrower, so some help texts wrap onto one more line. In the before and after pictures of the affected pages
  nothing overlaps, and nothing is cut off that wasn't before.
- The name can still lose its last letters in the wider list while you search Settings, because the number of matches
  takes some of the row. The page's heading shows the whole name. I left it because fixing it would take another 16
  pixels or so from every settings page.
- The label that names the agent in the slash command menu is 4 pixels wider, as the plan expected, because the new name
  was one pixel too long for it.
- Typing "acp" in the launcher's search no longer finds this agent, because the search looks at the name. "antigravity"
  and "farhelm" find it. The plan left out a special case for "acp", so that the search keeps to the names people see.

### Open questions and possible follow-ups

You may want a decision on one point of wording. The user-facing text review found five older sentence patterns that
read awkwardly with a name that has brackets of its own. The first four give two sets of brackets, as they did with the
old name:

- the model rows in the launcher's search, for example "Model: gemini-… (Antigravity (Farhelm), past launch)";
- the model rows in the launcher's model list, when it shows the models of several agents;
- the message that switching to another agent changed the permissions, "… (Antigravity (Farhelm) doesn't support …)";
- the mark in the template editor, "Antigravity (Farhelm) (not supported)";
- the note beside the launcher's prompt, "sent once, as Antigravity (Farhelm)'s first message".

You can leave them. That costs nothing, and they only look clumsy for this agent. Or you can have them reworded, with a
dot instead of the outer brackets in the model rows and the template editor ("Model: gemini-… · Antigravity (Farhelm) ·
past launch"), a dash in the permissions message, and "sent once as the first message to Antigravity (Farhelm)" beside
the prompt. That is a small change, but it would show up for every agent, which is why I left it out of this one. I
recommend having them reworded.

Nothing else needs a decision. Some places still have the old name:

- The documentation pages. Changes like this one don't edit them, so I left a note for the next docs refresh. It lists
  what to rename and what to leave.
- 53 unreleased changelog notes from earlier changes. The plan excluded them, and they are rewritten at release time
  anyway. This change's own note asks whoever writes the next release's changelog to use the new name throughout.
- Three entries in `TODO.md`, the planning notes for this agent (`efforts/direct-agent-experience.md`) and some review
  findings still in the queue. I left them because they are your own text or dated findings, and the plan didn't list
  them. An agent working from one of them could take the two names for two agents, but I don't think that justifies
  editing them.

### The PRs

- [#6029](https://github.com/scode/farhelm/pull/6029/changes): rename Antigravity (ACP) to Antigravity (Farhelm).

### Checks

The desktop app's tests and the picture comparison ran on the delivered code, except that one comment in the app changed
afterwards. The other tests ran a little earlier and are reused, as explained with them.

- The desktop app's tests for the parts that show an agent's name (`cargo nextest run -p farhelm-gui --lib`, selected
  modules): 3490 passed (run `c0557a0e-f04d-4cb6-bd87-ebf03e6dbedc`). The Host settings tests were not part of this run.
  They passed with the wider list in an earlier one (run `5d13be73-7474-4f8b-ab4c-78ef4f175d2c`, below), and since then
  only one test and the comment changed.
- The tests of the shared protocol code, the helm, the supervisor and the command line that involve this agent: 1647
  passed (run `ac1e630c-bc39-4ebb-80bb-6218101ee17d`). Reused: only desktop app code changed after this run, and these
  tests don't use it.
- The app's reference pictures (`scripts/check-gui-goldens.py`): 139 scenes changed, in light and dark, 278 pictures in
  all. I looked at every changed scene in light, and measured that each one changed in exactly the same area in dark.
  The new pictures are published, and a complete comparison against them passed (run
  `6e64b993-9073-459a-adf7-862b4edec0dd`). The published pictures are from run `b6adbe19-27ab-41c6-8f51-f71017cd91d5`.
  Two earlier runs drew the ones I looked at along the way: `f0173fc3-a70d-4a35-9e55-9b8456780727` before the list was
  widened, and `2880d057-ab80-4403-8943-d7d40bd1e00a` for the settings pages after it. The settings pictures were the
  same in the published run.
- `cargo clippy --workspace --all-targets` with warnings denied, the desktop app's own lint rules, the test-sleep check,
  `cargo fmt --check`, the changelog format check, the spec tree check and the check of the agent instruction files: all
  clean.

Failed runs on the way, all caused by the longer name:

- The label that names the agent in the slash command menu was one pixel too narrow (run
  `05e5101e-2c29-432a-b21e-391041445701`), so I widened it.
- Two launcher tests failed (run `f73faaed-e1a3-492a-beb4-0dcaea4982dd`). One typed "ar" into the launcher's search and
  expected no match in this agent's name, but "Farhelm" contains it, so the test now types letters the new name doesn't
  contain. The other checks that the launcher's row of agent buttons wraps to at most two lines. Most of the app's tests
  use a stand-in font with wider letters than the real one, and with it the row needed three lines. With the app's real
  font it takes two, so this test now uses the real font.
- After I widened the list, one of 454 tests of Settings, Host settings and the launcher failed (run
  `5d13be73-7474-4f8b-ab4c-78ef4f175d2c`). It checks that a refused choice of what a link click does is shown with its
  error message in the smallest window. With the stand-in font the error no longer fit. With the real font it fits, by
  half a pixel (measured in run `1d744a04-9321-4e5f-8b3c-9665057de84d`), so this test uses the real font now too. It
  passes in the final run. The other 453 tests passed in the failed run.

I also proved that the three new tests notice the mistakes they are for: with the old list width, and with the agent
named again in the notice and in the hover help, each failed as it should (run `96704642-bf96-443e-baad-104212bce965`).

Not a clean pass: `dprint check` (Markdown formatting) reports six files. All six were already reported before this
change, so I left their formatting alone. This change edits two of them (`.agents/run-all-tests.md` and
`.agents/validation.md`), only to replace the name.

Skipped:

- The desktop app's tests of parts that don't show an agent's name and whose code didn't change. They compile (Clippy
  covers them).
- Tests with a real Antigravity. They cost paid turns, and the messages Farhelm exchanges with it didn't change. The
  only changed text an agent can read is the name, in the output of `farhelm agent instructions` and in error messages.

### Review gate

- The code review (opus, high effort) found no defect. It had three small notes: that a search in Settings can still cut
  the name, which a comment now says; that part of two new tests repeats what their first check already covers, which I
  kept because it spells out what the test is for; and the old name in `TODO.md`, covered above.
- The spec-compliance review covered the whole change in four parts: reviewed clean at the delivered revision.
- The user-facing text review found that the texts this change edits read well. It suggested rewording five older
  sentence patterns, listed under possible follow-ups. No wording changed after it.

### Landing

#### What else landed

This plan landed alone. Three others reached main after the version it was built on: the size limits on imported
configuration files (`config-bundle-snapshot-cap-invariants`, #6007), the refusal of permission requests after an
over-long agent message (`acp-overlong-tool-call-guard`, #6022), and the question before deleting marked sessions with
open tabs (`bulk-delete-open-tabs-confirm`, #6027).

The last one meets this plan on one page. It changed a help text on the Sessions page of Settings, and this plan makes
the list beside every Settings page wider. So neither plan's reference pictures of that page were right any more. I
redrew the pair, light and dark, from the combined code and published it. I looked at both: they show the new help text
beside the wider list, and nothing is cut off. The other 712 reference pictures came out exactly as this plan had
published them.

The only other conflict was in `TODO.md`, where the entries of two finished plans stood next to each other. Both are
gone.

#### The landing's review

Four reviewers, each with a part of the rules, checked the rebased change against the specs and for bugs. One of them
also checked how it works together with the three plans above. None found anything to fix. Apart from the two redrawn
pictures, the landing changed nothing in the plan. The landing changed no text in the app, so the wording review wasn't
repeated.

#### Leftover

The executor's report stands, and so do the leftovers the executor listed. Five older sentence patterns read awkwardly
with the new name. The executor recommends rewording them but left them for your decision, because the change would show
up for every agent. Some places also keep the old name, for the reasons the report gives. Two details in the report are
out of date:

- The unreleased changelog notes that still use the old name are now 54, not 53, because #6022 added one.
- It reuses a test run of the helm, the supervisor, the protocol code and the command line. #6007 and #6022 changed that
  code since, so I ran those tests again on the rebased code, with the app's own suite. See Checks.

#### Checks

Checks run now, on Linux, on commit 1f3de252, which is the rebased plan before the two redrawn pictures were entered in
its picture list. That entry is the only difference from what landed, and only the picture comparison reads the list.

- `python3 scripts/check-gui-goldens.py --update`, which draws every scene of the app; of 714 pictures, 712 are the same
  as the published ones, and the other two are the redrawn pair (run 112282ba-0e0e-4b2d-89b3-4cc0f942b2bc).
- The whole desktop app library suite, `cargo nextest run -p farhelm-gui --lib`; 5019 passed, and the 4 others are
  ignored by design (run 944443d6-89e6-45d7-a391-0447f4d13f73).
- The unit tests of the helm, the shared protocol code, the client, the supervisor and the command line,
  `cargo nextest run -p farhelm-helm -p farhelm-proto -p farhelm-helm-client -p farhelm-supervisor -p farhelm --lib --bins`;
  5228 passed, and the 15 others are ignored by design (run 76fbadbc-083a-4871-b651-318c0121165b).
- The end-to-end tests of launches and of agents that Farhelm draws itself,
  `cargo nextest run -p farhelm --test e2e -E 'test(/^(structured_launches|direct_agents)::/)'`; 55 passed, one of which
  skipped itself because this machine has no zsh, so starting a drawn agent under a zsh login shell went unchecked (run
  e6c2f703-84bf-4672-a6d3-7b0f761f176b).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- `cargo fmt --all --check`, `python3 -B scripts/spec-for check`, `python -B scripts/check-test-sleeps.py` with the
  isolated interpreter, `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py` and
  `python3 -B scripts/test-gui-agent.py` passed.

Not a clean pass: `dprint check` (Markdown formatting), run on the documents this plan changes, reports two files,
`.agents/run-all-tests.md` and `.agents/validation.md`. They are among the six the report mentions, and main has the
same two reports without this plan.

Reused: none.

Skipped:

- The other end-to-end tests, and the smoke test that drives the real app. The plan changes a name, the words of one
  notice and one hover help, and two widths, and nothing those tests check depends on any of them.
- Tests with a real Antigravity. They cost paid turns, and the messages Farhelm exchanges with it did not change.
- Tests on a Mac, which this machine cannot run. The wider Settings list and the wider agent label in the slash command
  menu were measured on Linux only. The label has about 3 pixels to spare. If a Mac draws the name wider than either
  allows, its last letters would be cut off.
- On-demand CI. Landing does not require it.
