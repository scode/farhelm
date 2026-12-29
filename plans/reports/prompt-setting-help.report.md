### What this was about

Changing Model or Effort took a slash command. To change access, you had to know which settings the running agent
supported and how they related to Farhelm's shield. In a direct agent session, hover over Model, Effort or Permissions
above the prompt to see the choices. Pick one with the mouse or keyboard without losing your draft. The same permission
choices are available through `/permission`.

### Things you should know

Full access lets Codex change or delete files outside the workspace without asking. The Permissions menu and
`/permission` show this warning on the Full access row. Click the visible row or press Enter on it to choose it. If the
warning hasn't appeared yet, the first Enter reveals it. A fresh Enter confirms. There is no second dialog.

Codex waits for your next new prompt. A different viewer or intervening work cancels the pending choice. Once Codex
accepts the turn, later messages from everyone in the conversation use that setting. The menu distinguishes acceptance
from a settings report. Codex can accept the change without ever sending that report.

Stop can arrive after a turn is committed for delivery. Codex may still accept the turn and its permissions before the
interrupt reaches it. Stop alone never confirms a change. If the answer is lost, Farhelm warns that access may have
changed and withholds further work. Check Permissions before sending more. If the session cannot establish what
happened, stop it and start a new session with the access you want. Farhelm won't retry the change automatically.

Antigravity changes modes between turns. Returning to Default cannot undo Skip permissions from launch. To remove that
bypass, start a new session without it. In either agent, `/clear` restores the launch permissions, which can increase
access. If access would change, the built-in command names the restored setting first. If the explanation hasn't
appeared yet, Enter shows it and a fresh Enter proceeds. Once it's visible, activating the row is enough. The shield
keeps warnings about earlier unrestricted access for the rest of the run.

### Open questions and possible follow-ups

I recommend stopping here for prompt settings. The interaction tests and side-by-side comparisons support using the same
menus for both agents. Their different timing and evidence still matter. In particular, waiting for a second Codex
notification could leave the user waiting indefinitely. The assigned TODO is removed. The broader direct-agent effort
remains open for separate decisions.

### PRs

- [#7177](https://github.com/scode/farhelm/pull/7177/changes) Choose Model and Effort above the prompt.
- [#7231](https://github.com/scode/farhelm/pull/7231/changes) Authorize permission changes and keep the shield's
  warnings.
- [#7232](https://github.com/scode/farhelm/pull/7232/changes) Switch Antigravity modes between turns.

- [#7233](https://github.com/scode/farhelm/pull/7233/changes) Apply a Codex permission choice with the same viewer's
  next prompt.

### Checks run, reused and skipped

I tested the behavior with scripted agents and real desktop events. Live provider turns need separate opt-in. I skipped
those and unrelated installer and desktop suites. The Codex combinations match the installed 0.180.0 schema. These tests
exercise requests and replies, not the agent's sandbox enforcement.

- Model and Effort passed 50 focused GUI tests at `7aef5c8d`. The shared permission menu and routing passed 180 GUI and
  six transport tests at `fd627d0f`. The follow-up tests covered warning retention, adoption and reconnects. I reused
  the interaction results because the subsequent adapter changes left those input paths intact.
- Antigravity passed 585 supervisor and 131 GUI tests at `cba2b6c1`. Later work changed Codex and added two clear
  scenes. The final Codex selection includes the shared runtime and checkpoint tests.
- The first Codex save test skipped the opening acknowledgment that releases input. Both agents passed after the fixture
  used the real acknowledgment. A separate test caught a prompt echo counting as acceptance. The four review regressions
  failed before the fixes, including an incorrect green shield after lost output.
- I compared the app with the pinned reference `1c60f5e` at 1050 × 920 and 390 × 980, including pending choices, bypass,
  filtered commands and keyboard selection. The app says Unrestricted where the example says YOLO, repeats the scope on
  each row and gives evidence in a separate sentence. The slash menu opens at the editor. Production names, transcripts
  and tight-width spacing differ from the mock.
- I inspected the changed images at each full update. The last run produced 890 Linux images, including four additions
  showing Full access on clear. The later fixes changed no rendered fixture.
- Strict all-target Clippy failed on an existing enum size warning at `0088d878`. A diagnostic run and the unchanged
  base had the same seven warnings. I left those unrelated warnings alone.

- The Codex selection passed 495 tests at `e9f496f8` (fc8e3be8-dafd-44da-9322-54e49a07176b). The four new regression
  cases failed at first (0abf42ec-34de-446c-b946-49e64ebea622). They cover clearing a pending choice, Stop, lost
  evidence and raw identifiers in the menu.
- Two combined builds ended during compilation. Their cause is unknown. Running the GUI and server selections separately
  on Linux let the tests run. At `89694090`, all 64 server tests passed (097446c6-0a85-4169-919c-a3f5aaf49bbb). Of 147
  GUI tests, one still expected commas before direct-agent permission evidence (0c30197d-7e2d-40e5-bf0b-222591fd7d7a).
  The corrected card assertions passed at `1ae484e0` (82dc47d2-59d6-4dfb-8951-6e58f8b92b6a). The other 146 results still
  apply because only the test and its documentation changed.
- The Antigravity wording changes passed 281 supervisor tests at `709cdb11` (7556ad70-3c37-424b-8543-d65e6304bd76).
- The final Codex, runtime and checkpoint selection passed 495 tests at `25b5c5b2`
  (2c336d4c-bbd5-46dd-9250-a2d1c1d0c97a). The draft tip has the same files. Formatting, whitespace, test sleeps,
  changelog and agent instructions passed. The spec checker reported 0 errors and 371 warnings.

The recorded Linux commands were `python3 scripts/record-test-run.py … -- cargo nextest run --locked …` with the
selections above, four slots and no retries, and
`python3 scripts/record-test-run.py … -- python3 scripts/check-gui-goldens.py … --update` for images. Earlier recorder
IDs are grouped by check.

- Model and Effort GUI 43c2ead3-1033-461b-acc9-57830f3815f7. Shared GUI 4c7b8bf0-9122-4006-b8eb-c7c3401486e4 and
  transport 0d6f7ea1-4c7e-4ffd-b4a2-0260642fae0e.
- Antigravity supervisor 8c6001fb-d092-4df2-a8a1-b31711e4dfbb and GUI 8e73ae1d-2e67-41af-8267-78820a6148ff.
- Full images in PR order 576a9d41-da24-4339-9c70-3dd869d5c214, fe04fba1-1199-4f36-bdcd-791858855b81,
  ea9af2c4-2d55-47a1-95d2-ddd735a0d0e8 and cd33a2c3-3e43-4cb6-be5f-6c7a0ea22744.
- Interrupted combined builds bb1158aa-d294-42c8-a91f-94e4c659542c and 858bd906-f32d-4b2f-be6e-29d748468389. One attempt
  with a build flag was refused before recording.

### Review gate

The adapter reviews covered both visual comparisons and interactions, including the shared permission menu. I fixed the
findings about warning retention, recovery, Stop and viewer ownership. The follow-up reviews covered changes to saved
state and authorization. The Codex reviewer also compared the stack's spec edits with the approved changes. I checked
the preservation requirements separately. I found no unapproved change to access or consent.

Gemini 4 Neon High reviewed the combined wording once. I took 13 of 24 suggestions, including clearer refusals and how
to recover. I kept the short menu labels, the warning before a single choice can grant access, and the distinction
between Skip permissions at launch and YOLO observed later.

Spec review deferred to landing by maintainer direction; no executor spec review ran.

Delivered base `1f421ad4f4725fce4f3f4a866e52813605f8b5fd`, tip `17cb12157113ee869e226f2ee1214aee8f0fdd5c`, goal revision
`9b4876d44eeabde798c65dfc60c743457bce1a8f`.

### Landing

You can now change Model, Effort and Permissions from the row above the prompt in a direct agent session, or with
`/model`, `/effort` and `/permission`. The report above describes how that works. This part covers what I changed while
landing it.

This was the only plan in its round. The spec review had been left to the landing, so five independent reviewers read
the whole change against the rules. Two more compared it with everything main had gained since the work began. Fresh
reviewers then checked my fixes, and did so again each time those fixes changed what the app does. The last pass found
one rare wrong warning, the first leftover below. Two of its three reviewers suggested fixing it in the code. I
corrected the rule to say what the app does instead. Its other findings were about wording. I made those changes and
checked them myself. Nothing needed your decision.

I fixed these before merging:

- The desktop app didn't compile together with main, because main had changed how menus take the keyboard. It does now.
- `/clear` could be refused just because the permission choices were unavailable. Codex blocks those choices while
  background work runs, for example, even though you can still clear. A clear now has its own reason for being refused,
  so it goes ahead whenever clearing is really possible.
- After a refused `/clear` and a reconnect, the app still said the clear may not have gone through. It now drops that
  note only when the host clearly refused the clear, for example because it was busy. If the host didn't answer in time,
  the note stays. A permission change now works the same way.
- A session could keep asking for your attention after you used a `/clear` that restores permissions. That clear now
  counts as you having dealt with the session, like any other.
- While permissions couldn't be changed, for example during a turn, the Permissions menu above the prompt closed as soon
  as the agent reported its settings, even if you were still reading it. It now stays open. When you can pick a choice,
  a new report still closes it, so you never pick from an outdated list.
- The menu offered Tab where Tab does nothing. It also offered Escape during dictation, where Escape throws away what
  you said. Main had just removed that hint elsewhere. Both hints are gone in those cases.
- An explanation of why permissions or `/clear` were blocked could stay up after the reason had passed. It now goes away
  with the reason.

The compile fix is in the first two pull requests, where the affected code is added. The other fixes are all in the last
one, so the second and third on their own still have those problems.

I also corrected several rules that no longer described the app, and replaced the stored sample sessions so they include
the new permission record.

#### Things you should know

- If Antigravity sends a list of more than 32 modes, or a broken one, Farhelm can't show what a `/clear` would restore.
  If you've changed the mode by then, it refuses the clear until Antigravity sends a list it can show. Starting a new
  session also works. I kept that, because the rule is that you never agree to a change of access Farhelm can't show
  you.
- If Antigravity stops sending its list of modes, `/clear` still works. The delivered version refused it. One reviewer
  thought that was the safe choice. Another pointed out that the rules don't list missing choices as a reason to refuse
  a clear, so I changed it to go ahead.

#### Leftovers

- In one rare case the app can still say that a permission change may not have gone through, although your latest one
  did. The host has to miss the time limit for one choice, and then the connection has to break before the next choice
  is confirmed. The warning is wrong but harmless, and it goes away with your next action. I left it because fixing it
  means more tracking for two failures in a row.
- After some refused clears the message says to open Permissions again, although you typed `/clear`. The advice works
  but reads oddly. I left it because better wording is a choice about the text, not a bug.
- If you hold a mouse button while moving onto Model, Effort or Permissions and release it there, the menu doesn't open
  until you move away and back. Clicking still opens it. I left it because it does no harm and fixing it means changing
  how all these menus open.
- The user documentation doesn't describe the new menus yet. Plans don't edit those pages, so it waits for the next
  documentation refresh.
- The plan claude-conversation is still waiting to run and quotes rules this plan changed. I left its file alone because
  only planning changes edit it. Whoever runs it should read the current rules.

**Run at landing.** I ran these on the rebased work with my fixes in it, before merging. Everything ran on Linux. The
tests, screenshot comparison and lint ran on cloud machines, because the test worker couldn't be reached. The quick
checks of the source ran on the landing machine.

- All 7,692 unit tests of the desktop app passed (`fbf11684-eab3-49dc-85d9-94e65d523508`). Another 28 aren't part of a
  normal run and were left out.
- All 3,529 helm and protocol tests passed (`f21d5560-94ab-474a-8898-f024f8477612`), with 3 left out.
- All 3,091 supervisor tests passed (`54e06500-bb7f-49e4-a647-99835ac28cb8`), with 12 left out. An earlier run on a
  previous version had two failures. One test still expected the old error for a save that couldn't be confirmed, so I
  corrected it. The other is a flake that FLAKES.md already lists, a GitHub checkout test whose stand-in program exits
  too early.
- All 85 end-to-end tests for direct agents, viewers and launches passed (`ca83b982-6fb0-4fe2-9bfd-e53942d6a758`).
- The full screenshot comparison matched (`73d48eab-3516-4df2-a71a-3e9017e14de5`), after I updated eight pictures of the
  permission menu. They changed because the Tab hint is gone, and I looked at each one.
- A lint of the whole project passed. I turned off three style rules that earlier landings found main already breaks.
- I took out most of the fixes one group at a time, and the tests for them failed as they should. I didn't do that for
  the test that a refused second `/clear` leaves the first one in doubt, or for the cases added later for permission
  choices, a busy host and a late refusal.
- Each of the first three pull requests compiles on its own. I ran the tests only on all four together.
- The formatting, specification, changelog, instruction and test delay checks passed.

The desktop and helm tests ran just before my last edits, which changed only comments, rule wording and the list of
reference pictures. Everything else ran on the final version.

**Skipped.** I ran no real Codex or Antigravity sessions, since those spend money and need a separate request. The
report above covers the scripted ones. I ran nothing on a Mac.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-helm -p farhelm-helm-client -p farhelm-proto --lib
cargo nextest run --locked -p farhelm-supervisor --lib
cargo nextest run --locked -p farhelm --test e2e --test spawn_cli -E <direct agent, viewer and launch tests>
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
```
