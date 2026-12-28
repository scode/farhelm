# Reopen model and effort choices after Escape

## What this was about

In a directly integrated chat, pressing Escape after typing `/model` or `/effort` could leave Enter adding a space or
doing nothing. Now Enter opens the choices again, even with trailing spaces. Focus stays in the editor. Opening the list
sends nothing. Enter on a visible highlighted choice still selects it.

## Things you should know

If a blocking question is waiting, the agent doesn't offer the setting or any choices, or the window is too short,
Farhelm explains why and keeps the draft and attachments. Once the obstacle is gone, press Enter again. A resize or a
late list alone won't reopen a dismissed menu.

Escape still dismisses suggestions for unfinished names and values. Browsing history doesn't open a choice list. A
recalled message or an agent command you explicitly picked keeps its meaning even when it reads `/model`.

## Open questions and possible follow-ups

None.

## PRs

- [#7087](https://github.com/scode/farhelm/pull/7087/changes) Reopen model and effort choices on Enter after Escape.

## Checks run, reused and skipped

- On x86_64 Linux, `cargo test --locked -p farhelm-gui --lib --no-run` checked the initial build. The recorder ran
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(direct_agent::) & (test(slash) | test(draft) | test(command) | test(choice) | test(setting) | test(model) | test(effort))'`
  with four slots and no retries at `23f4d1477e01`. All 221 selected tests passed, with no runtime skips
  (`cbe86fb7-b4b0-4ba4-9982-9d4fb45fa90c`). They covered keyboard selection, draft identity, retries and a resize
  between drawing a menu and showing it. After the resize fix, I repeated the same selection at `a18cfabf44e7` with the
  new regression test. All 222 passed with no runtime skips (`c230a0ba-82db-45bc-92d5-738769630314`).
- `rustfmt --check`, `dprint check`, `git diff --check`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format` and `python -B scripts/check-test-sleeps.py` passed.
  `python3 -B scripts/spec-for check` reported no errors and 370 warnings. The six warnings on touched paths concern
  wording about current conditions and unrelated file references. The spec review found no rule or ownership changes
  needed for those warnings.
- After changing only the window-height advice, I reran the affected test through the recorder at `e48c761975a1`.
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(=direct_agent::tests::slash_menu::a_request_for_choices_waits_for_room)'`
  passed (`89c2b5b0-2c89-4956-9367-74a6596cca32`). I repeated the Rust formatting, whitespace and spec checks. The other
  221 tests and remaining source checks from `a18cfabf44e7` still apply because their inputs are unchanged.
- I skipped the workspace suite and screenshot comparisons because this changes how the editor handles input and uses
  the existing refusal line. Drawing, host behavior and storage are unchanged.

## Review outcome

Opus caught misleading advice during history browsing and for typed values, a lingering room warning and a test that
checked too late. I narrowed the refusals, cleared the room warning on draft changes and added coverage. The whole-stack
spec review found that an old list could come back after a resize if a blocking question or missing setting prevented it
from opening. That could make a retry choose the old default. I closed the hidden list before refusing the request. A
fresh delta review verified the fix at `a18cfabf44e7`. The user-facing text review suggested naming the window in the
resize advice. I made that wording correction and verified it locally. It changed no behavior or spec requirements.

### Landing

Enter on a bare `/model` or `/effort` now opens the choices again after Escape.

This landed together with seven other plans. #7088 (messages typed during `/clear`) changes the same chat pane, but not
commands or their menu. Since this work was built, main had gained three earlier plans (#7090, keeping the typing line
in view, #7091, clearing setup advice when you adopt a replacement host, and #7092, when Farhelm offers to forget a
container host), the v0.48.1 release notes and planning text. #7090 also touches the message box, and choosing a command
still works with it. An independent reviewer compared all of these and found no conflict in behavior. The only conflict
was in the TODO list, where I removed only this plan's entry and kept the others.

I made one fix. If the window was too short for the choices, Farhelm said to make it taller and try again. If the agent
then exited, that advice stayed on screen after the message box was gone. It now goes away with the message box. I added
a test and checked that it fails without the fix.

The executor had already had the whole change reviewed against the rules. An independent reviewer read all of it again
here and found that case. A second fresh reviewer then checked the fix and found nothing more to fix. The run without
the fix is `7c0ad811-adde-478e-95df-f1192a01e57e`.

Two small things remain:

- The note about the window being too short takes up a line or two itself. If you make the window only just tall enough
  for the choices, Enter can be refused once more until there is room for the note too. I left it because the advice
  stays true and any edit clears the note.
- Some older notes in the same place, such as the one for an unknown choice, can still stay on screen after the agent
  exits. I left them because they were like that before this plan.

Neither has a TODO entry, so they need one if you want them changed. The only other things I left are three older style
warnings, described with the checks below.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface and the helm with all eight plans in
place. All 10,169 that ran passed (`f5c0b8ad-0740-4a9d-a096-75c5b6691abe`). I then made a small fix to #7087 and rewrote
a test in #7102 (their own reports have the details). After that I ran the desktop interface's tests again on the final
code, and all 7,273 passed (`8f41601f-77b1-4311-acd3-ef66c07672de`). Neither change touches the helm's code, so its
results still count. The first run skipped 21 tests that are marked to be run separately, mostly benchmarks. Two of them
need a real Mac.

The Rust linter passed for the desktop interface and the helm, and again for the desktop interface after those changes.
I allowed three style warnings that were already on main: a type with one much larger case (`large_enum_variant`), a
roundabout error check in a test (`err_expect`) and a needless copy in tests (`cloned_ref_to_slice_refs`). I left them
because they are unrelated to this work. They have no TODO entry, so they need one if you want them fixed.

I skipped the reference screenshots. None of them shows the new messages, and the controls that do appear in them, such
as Send and Cancel on a live recording, look the same as before. I skipped the protocol tests because no plan changes
that code, and for the supervisor I ran only its tests of direct chats, which include code that #7088 changes. I skipped
the end-to-end and installer tests because the unit tests cover the changed parts with stand-ins for SSH and the hosts.
I used no live hosts and ran nothing on a Mac because this round's test machine is a Linux machine with simulated hosts.

The spec check reported no errors and 370 warnings, all older. The formatting, whitespace, changelog, TODO and test
delay checks passed. While I was checking and merging, main gained only planning text, including #7107 and #7110, so the
test and linter results still count. Apart from that text, main now matches the tree I tested.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-helm --lib
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/direct_agent::/)'
cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
cargo clippy --locked -p farhelm-supervisor --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
