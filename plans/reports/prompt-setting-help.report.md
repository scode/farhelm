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
