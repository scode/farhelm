## What this was about

An Enter meant for a control that just disappeared could launch or discard a draft, delete a container or reach an
agent. When **Keep sessions running** goes away with focus, Enter now goes to **More options** on the Agent tab, **Save
as template** on the Command tab or **Refresh** in Settings → Containers. Moving focus elsewhere first wins.

After a session, group, marked-session or host menu closes itself, including a right-click menu, a session that gets
focus back ignores plain Escape and Enter for half a second. A caught press stays caught while held. Another key, a
click or input from an input method ends the interval. Closing the menu yourself works as before.

Reopening a waiting form while another launch starts used to let a press wipe out a pending question. The form now keeps
the question about running without permission checks or creating a billed sandbox. Cancel works, and the other answers
say why they are disabled. A refused launch shows the reason even in a small window. Once the answers are enabled on
screen, it takes a fresh press to start. Editing the draft still retires the question.

## Things you should know

Replace and Restart show the original session's current title. If it leaves the list, they use its title when the form
opened. Long titles can be shortened on screen so the explanation of what Replace deletes stays visible. Assistive
technology gets the full title.

Each waiting notice names the newest form it opens, when a name is available, and counts the others behind it. A
question or an incomplete quick launch gets its own explanation. A restart whose answer was lost might have succeeded,
so the notice reports trouble restarting without claiming the session stopped. Opening a form or renaming a session
updates the notice in place. Dismissed notices stay dismissed until new work needs attention.

## Open questions and possible follow-ups

The executor left one possible Mac focus issue for separate investigation. With **Keep sessions running** focused,
clicking an agent can open a setup question. If the warning disappears while that question holds focus, Escape followed
by Enter might still activate a nearby button such as Launch or Cancel. A reviewer identified this from source. I
haven't reproduced it on a Mac. The plan explicitly excludes the inline setup question.

The keyboard shortcuts guide still says Enter and Escape go straight to a focused terminal. The next docs refresh should
mention the half-second exception. Code plans leave those pages to the docs flow.

## PRs

- [#6847](https://github.com/scode/farhelm/pull/6847/changes) Safe focus after the logout warning disappears.
- [#6856](https://github.com/scode/farhelm/pull/6856/changes) Guard Enter and Escape after a menu closes itself.
- [#6861](https://github.com/scode/farhelm/pull/6861/changes) Keep pending confirmations while another launch starts.
- [#6868](https://github.com/scode/farhelm/pull/6868/changes) Name the session and explain why a form is waiting.

## Checks run, reused and skipped

Recorded Linux Boat runs used `cargo nextest run --locked -p farhelm-gui --lib -E …` with four slots and no retries.

- Focus, launcher environments and Containers at b9b34b7f passed 60 tests (73a8c24c-5bab-403c-8dd4-edb6c8865577). Later
  changes leave the disappearance handling intact.
- Menu, focus, layer, attention and session pane tests at 8ac65ffb passed 701 (c4bb8410-9dab-4393-b73d-7c33811602f2).
  After a caught press was made to count as attention, 18 targeted tests passed at ce0549bf
  (06f530ce-2350-4184-ae7c-b42bf9092c52). Later changes to that guard were documentation only. Two earlier group-menu
  fixture failures (6fcb7170-33ce-4636-b3c4-6466080693c9 and 8827471b-a745-4e62-81c6-38843fb3f59f) led to checking the
  actual label and separating the Mac and Linux focus cases. Both passed (e6137a3f-fa69-4faa-b956-c314bdd55ac4).
- The sandbox Cancel test failed (dc304914-3b9e-4541-9d50-d0a4ec6de48a). The alert could move the button out of sight.
  After revealing the alert and scrolling back to a visible Cancel, the test passed on its own
  (275866ad-6d0f-4136-8bdd-08bbe09f7eb7), then all 149 launcher confirmation and dialog tests passed at dde728e5
  (5a90ce05-18f7-4643-bcb9-425d37fa237e). The dialog mechanism hasn't changed since.
- Launcher, main view, template and quick switcher tests at dce5e29c passed 1,508
  (85ddfa8d-5f3b-4128-811e-99477a79bd33). Full `scripts/check-gui-goldens.py --update` at that revision
  (e3983fdf-b870-41e1-aa36-ce50abcc5f56) matched the earlier inspected update (761ddc5d-a667-40d1-a5b2-d3e9b4ee1a21).
  Published the ten intended light and dark launcher pictures.
- After the wording review, the same 1,508 tests passed again at 6e00f96c (d92e36c8-bb9e-4c90-afa3-9a69169a65bd). I
  inspected the full screenshot update (d2771e99-c6e6-4f67-afce-68c7d7d2dad7) and published the ten revised pictures.
  Only the screenshot manifest changed after those checks.
- Changed-file rustfmt and dprint, diff whitespace, changelog format, test delay, instruction, TODO picker and spec
  checks passed with existing citation warnings. The change stays in the desktop UI. I skipped unrelated suites and
  exercised both click-focus policies in process on Linux, without native Mac input.

## Review gate

Opus at high effort reviewed each PR. The fixes included covered focus changes, held keys, showing the wait message in a
small window, and keeping the deletion explanation visible with a long title.

The first three PRs were reviewed against the specs and verified through delta reviews. I corrected the fourth PR's
summaries locally to match the detailed rules on accessible names and uncertain outcomes. All three parts of the
independent whole-stack spec review passed at d4760c19.

I applied all three suggestions from the Gemini 4 Neon High text review. Titles are quoted, the explanation under a long
title stands alone, and notices ask the user to answer a question or finish choosing settings. I verified these wording
changes locally against the reviewed rules at 30301b01. No spec or behavior changed.
