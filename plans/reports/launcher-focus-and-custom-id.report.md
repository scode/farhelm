# Launcher focus and missing custom agents

## What this was about

Fixing a problem in Settings can make the button that opened Settings disappear. The next Enter could then launch a
session or start a paid snapshot build. As requested, New sandbox keeps **Open Settings → Recipes** visible and returns
focus there. Elsewhere the launcher uses **Cancel**. This works when a helm update arrives with Settings open, when
Settings closes and when the account read finishes later. Clicking without focusing the button or moving focus elsewhere
leaves focus where you put it.

**Restart with…** used to tell you a custom agent was gone without telling you which ID to use. It now names the ID and
carries it into **Add custom agent** from the launcher. An existing draft wins. Typing a display name keeps the supplied
ID. Leaving the suggestion untouched or clearing the whole form lets you close without discarding anything.

## Things you should know

- As requested, **Supports session resumption** stays unchecked. Its permanent, searchable help explains why sessions
  started on the Agent tab need it and sessions started on the Command tab use their own resume command. The latter can
  still open **Restart with…** when the agent is gone. The Agent tab's disabled menu item explains the problem.
- Deletion can race with a submitted restart. The helm now identifies that specific refusal so the launcher and session
  row can name the missing ID even when a refresh failed. A restored agent becomes usable again even if you switched
  sessions before the reply. The original error is still there when you return through the notice.
- Farhelm can reserve an ID after you saved a session. Add shows that ID but Save still refuses it. Plain **Restart**
  can use the saved launch when available. A malformed value from a host is shown escaped and leaves Add blank so
  removing a line break cannot turn it into a different ID.

## Open questions and possible follow-ups

No product decision is outstanding. The review found that after adding an agent the existing editor calls back into
Settings to change pages, despite the rule against child views updating their parents (R-0M22M). I left that alone. It
predates the change, and the new focus handover observes the editor independently. Changing navigation would be a
separate refactor.

## PRs

- [#6752](https://github.com/scode/farhelm/pull/6752/changes) Return focus to Recipes or Cancel when a Settings button
  disappears.
- [#6767](https://github.com/scode/farhelm/pull/6767/changes) Identify the missing custom agent and prefill Add.

## Checks run, reused and skipped

- Recorded Linux nextest runs with four slots and no retries covered launcher, Settings and session header behavior
  (`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/launcher::|settings::|session_pane::header/)'`). All 1,560
  passed on the first PR (aa657f5e-2760-4911-bf43-a344b28fce9c) and all 1,575 on the final tree
  (fc1f1ebc-459f-429e-930d-ddd130783275). No runtime skips. Early new focus tests assumed a redraw had not occurred or
  that Build was available. Corrected those fixtures and reran narrowly before the full selection.
- Reused 10 passing helm and protocol restart and marker tests (ef52204b-f025-4313-87f1-98c49aabf26d) and Clippy for
  those crates from 2d52500753a7. Only a comment changed there afterwards.
- Inspected and published 20 changed light and dark Settings references. Full `check-gui-goldens.py` comparisons passed
  on the first PR (7c2a386b-e39f-4e6a-b375-61a7c1264585) and at 4789c83f48b2 (e1b29599-34bf-4e57-bdb6-ef52b4491648).
  Reused the latter because the final wording affects deleted-agent **Restart with…** messages, which no reference scene
  draws. Interrupted attempts counted for nothing.
- GUI Clippy with warnings denied, all 120 GUI lint demonstrations, Rust formatting, spec checks, changelog format and
  the test sleep check passed. Skipped the full workspace and live harness suites. The changed paths use the desktop and
  helm, with no changes to supervisor execution or the custom agent CLI.

## Review gate

Opus High reviewed each PR. Both PRs were verified through follow-up spec reviews, including delta reviews. The
three-part whole-stack review was clean at 77513414ff96. Gemini 4 Neon High caught two wording issues. I clarified that
only **Restart with…** needs the agent registered again and used the actual **Restart** action name in the fallback.
Those changes, their test assertions and a helm comment were verified locally at ee76225ffacd.

### Landing

#### What else landed

This plan landed alone in its round. Since it was started, main had gained these PRs: #6698 to #6703, #6721 to #6723,
#6729 to #6733, #6735 to #6738, #6742, #6745 to #6751, #6753 to #6762, #6764, #6765 and #6768. #6764 changed the
launcher too: it explains there when a Claude command loses conversation tracking. #6758, #6762 and #6765 changed how
dialogs show warnings, which button they start on and how they scroll while you type. None of it gets in this plan's
way. The only conflict was in TODO.md, where each plan removes its own entry.

#### The landing's review

Three reviewers split the written rules between them, and each also read the code and tests for bugs. A fourth read the
plan against everything main gained. All three rule reviewers found the same small bug, and the fourth found one
outdated TODO entry. Nothing needs a decision from you.

What I changed, all in #6767:

- **A button that led nowhere.** Some IDs can never be registered again: one that is malformed, or one that Farhelm has
  since taken for a built-in agent. **Restart with…** already said so for a deleted agent with such an ID. But it still
  showed the button to Settings, where the form was either blank or filled with an ID that **Save** refuses. Now the
  button is only there when adding the agent back can work. The **Add custom agent** form no longer takes over a
  reserved ID either. I changed the tests and the rules' texts to match.
- **A TODO entry** about keyboard focus after **Keep sessions running** pointed at the entry this plan completes. It now
  points at the rule the launcher follows.
- **A queued review finding** about the words for a deleted agent no longer lists **Restart with…**, which this plan
  took care of. The rest of it stays queued.
- Line breaks in two rule files, and a sentence about IDs that can't be registered again in the draft release note.

Two fresh reviewers then checked the button change. They found the code right and two sentences in the rules outdated.
Two more checked those sentences and found the wording of one still not exact. I corrected that myself against the code
they had read. All four suggested a test that a reserved ID gets no button, so I added one.

#### What changed in the report

- "Farhelm can reserve an ID after you saved a session. Add shows that ID but Save still refuses it" is no longer true.
  For such an ID there is now no button to Settings, and the message still says that the ID can't be registered again.
  The same goes for a malformed ID, which the report says leaves the form blank. The launcher no longer opens the form
  for it.
- The test results in the report are from before the landing's rebase. The results below are from after it.
- The commits it names are from before the rebase, too. The PRs' commits have new ids.
- The PRs are no longer drafts.

#### Leftovers

- One the executor left, described in the report: after you add an agent, the form itself tells Settings which page to
  show, which the project's rules for the app's code don't allow. The report names no effect a user would see. The
  executor left it because main had it before and changing it would be a separate refactor. Nothing tracks it.
- One a reviewer raised, which I left: when a registration is deleted elsewhere while you have unsaved edits to it, its
  page offers **Save again** even if Farhelm has since reserved the ID. Save then refuses it with the reason. Main had
  that before, it is outside what this plan changed, and it needs both rare things at once. Nothing tracks it.
- One for the docs, which a reviewer raised and I left: the page about custom agents doesn't say that **Restart with…**
  needs a deleted agent's exact ID back. Code changes don't edit those pages, so the next docs refresh can add it.
  Nothing tracks it.
- One reviewer called part of the design more than it needs: the helm marks its refusal when an agent is missing, and
  the launcher remembers that. It only matters when the app's own list of agents couldn't be refreshed. Without it, you
  would then see only the helm's plain refusal, without the button to Settings. The lead reviewer looked for something
  simpler that covers this case and found nothing, so I left it.

#### Checks

Checks run now. What lands is the content of commit bc057ef4. Merging gives the commits new ids. The full runs are from
d90996f2, before the change to the button described above. That change touches only the app's launcher and Settings, so
I did not repeat the full runs. I ran the tests of the launcher, Settings and the session header again, from 8ab338e9.
bc057ef4 differs from that only in the text of rules, the draft release note and the tests of **Restart with…**, which I
ran once more.

On the test worker (Linux on arm64), on d90996f2 unless it says otherwise:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6363 passed, 19 are ignored by
  design (run fe6ced6e-e9e2-417c-af55-17711adde8e3).
- The workspace's lints, `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings`; passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 steps in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run 0281d077-e952-4dfd-a8d1-0e63ec931125). Every
  step of the second passed (run b6d70c22-c596-4182-a422-3412e0fada99).
- On bc057ef4, the tests of **Restart with…**,
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/launcher::restart_with_tests::/)'`; all 65 passed (run
  856ed92c-544b-4f27-ab9f-65d06ce2af85). `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` is clean.

On two rented cloud machines (Linux on x86_64):

- On d90996f2, all tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7693 passed,
  180 are ignored by design (run 21424607-9d38-479b-bde6-16dfe91cdbdb). One of those that passed checked nothing,
  because it needs zsh and the machine had none.
- On d90996f2, the app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  7749f3aa-742e-4241-a0ad-80841e0b86d4). I did not repeat them: no picture shows a deleted agent in **Restart with…**.
- On 8ab338e9, the tests of what the landing changed,
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/launcher::|settings::|session_pane::header/)'`, and
  `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`; all 1575 tests passed (run
  4bf30ea4-df26-4e29-8cd9-931cce606a83), and the lints are clean.

On the development machine:

- On d90996f2: `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98
  passed (run 1d303bb5-45ac-403b-84bc-e45f5eef8118). `python3 scripts/check-crate-layering.py` passed.
- On bc057ef4: `python3 -B scripts/check-gui-lints.py` passed.
- On bc057ef4, these passed: `python3 -B scripts/spec-for check` (0 errors, also at each of the two commits),
  `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter, and
  `dprint check` (Markdown formatting) on the changed files. The first run of `dprint check`, on d90996f2, found two
  files with wrong line breaks, which I fixed.

Skipped:

- The user-facing text review. The landing removed a button in one case and changed no words the app shows.
- A real screen reader. An unattended run can't judge what one says.
- Trying the changes by hand, on Linux or on a Mac. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
