### What this was about

To open a remote picker from a Codex reply you had to expand the line, find the address and Cmd-click it. In both Codex
and Antigravity chats you can now hover over the label, check the destination and Cmd-click the label itself in the Mac
app. Hovering never visits the page, which matters for single-use links.

### Things you should know

A plain click after the preview appears opens the address on your computer. For a remote session's localhost link, the
Mac app names the host and port and offers a tunnel where possible. Once the preview appears, Cmd-click alone uses that
route and asks for consent if needed. A refused tunnel never falls back to your Mac. Linux still opens localhost on your
own machine without a remote-host warning.

Before the preview appears, a plain click and a Cmd-click both reveal just that occurrence’s address. Neither opens a
browser or starts a tunnel, even after the preview appears. Changing Cmd in a way that switches routes cancels the
click, even if you switch back. Selecting text and copying a table still copies what you see.

Right-click or Mac Control-click shows the destination and available commands. Copy link copies the full browser
address. If the full destination won't fit in the menu, only Copy link and a warning remain. If those don't fit, no
action is available. A menu waiting for the host check stays copy-only. Reopen it to see the available routes. An early
Enter acts once on the choice you made as soon as the menu appears. Dismissing the menu by clicking another link leaves
that link alone.

### Open questions and possible follow-ups

I recommend stopping here for links. Both chat integrations now share the terminal’s destination checks. The issues we
uncovered came from moving text and input arriving before the preview, both covered by rendered tests. For the broader
effort, take one step before planning more. Try a remote picker in everyday Mac use, including with VoiceOver. The Linux
tests exercise Mac routing and accessible names but cannot tell us how the spoken warning feels. The Antigravity guide
still describes the old gesture. The plan reserves that correction for the next docs refresh.

### The PRs

- [#7122](https://github.com/scode/farhelm/pull/7122/changes) lets you inspect and open a link from its label or reveal
  a single address.
- [#7125](https://github.com/scode/farhelm/pull/7125/changes) adds the link menu and explicit Copy link.

### Checks run, reused and skipped

All runtime runs used the test recorder and locked nextest on Linux with four slots and no retries.

- The initial 100 chat checks passed on `3c0d9543`. On `c9942713`, 1,263 of 1,266 GUI tests passed. Two assertions
  counted invisible direction markers and one fixture failed to pin a table heading. After correction all 26 focused
  cases passed on `83159586`, then all 1,269 selected chat, host-text and tunnel tests passed on `67d5c9db`, before
  later review fixes.
- On `3830b810`, 14 of 15 menu tests passed. A press on the same row could leave the menu up and reach the link
  underneath. After fixing dismissal and distinguishing partly visible prose from clipped table cells, all 18 focused
  cases passed on `dc5c4e8b`. With the final outside-press handling, `farhelm-gui --lib` passed all 1,484 selected chat,
  layer, menu, disclosure, tunnel and host-text tests on `b84f96af`, the same tree as `f85d654e`
  (`5f421fe2-d914-4951-b81d-7a73fd51d28b`). These include compact replies at normal and narrow widths, scrolling, early
  keys, focus return and clipboard ordering.
- After review corrections the same GUI selection passed on `8bc0441c` (1,484), `b5029353` (1,487), `df4d919a` (1,490),
  `a0e4069d` (1,493), `4ef26bce` (1,495) and `2161f593` (1,496). All 1,497 passed on `a7d6f96a`, the tree at `b66379ee`
  (run `b9b57c44-3763-4aa8-af74-8156d61aa198`). This includes the case where a file save ends just as the chat changes.
- Reran all 1,497 selected GUI tests after the wording changes. They passed on `a63e1f43` (run
  `7bcdec2d-a20b-4aa0-a9ce-485dce0ac14b`). I reused that result and the split sleep check for `00de9618` because only
  rustfmt line wrapping changed afterward.
- Reused all 149 grid-model tests on `c9942713` and 33 helm tunnel tests on `0a369b3f`. Those crates were unchanged
  afterward. The tests compare warning evidence and check one rewritten open at a fake native browser. No real picker or
  vendor session was needed.
- Formatting, whitespace, instructions, changelog, TODO and spec checks passed. The spec checker reported 370 warnings.
  Review found none requiring action on these changes. The warnings on relevant files concerned examples,
  cross-references and ordinary wording. The approved Mac wording exceeded the tunnel chapter's size limit by 421 bytes,
  so the chapter records a size allowance. The sleep checker hit its 64 MiB source limit. I verified the Rust file
  inventory and ran the unchanged checker on two subsets, including the shared module where needed. All 335 delays had
  explanations. Skipped unrelated suites and release screenshots because this changes chat link interaction.

### Review gate

Independent Opus reviews caught missing gesture tests, outside presses reaching the reply, and menus closing too early
on partly visible text. Those cases now have regression tests. The whole stack went through spec review and the fixes
through independent delta reviews. The last review was clean at `b66379ee`. Corrections included keeping a refusal
visible through repeated clicks, closing a withdrawn preview, and stopping a drag from copying text that changed before
repaint. Correcting another reply leaves a valid menu choice or selection intact. A file result still appears in the
visible chat. The wording review led to three changes, verified locally. Copy link and Tunnel and open have clearer
help. The menu labels the click instructions “Clicking the link in chat” so the full warning stays visible without
suggesting that modifiers change a menu choice.

### Landing

In chats with Codex and Antigravity you can now see where a link label goes, open it from the label, or right-click it
for a menu.

This landed together with four other plans. #7131 changes where focus goes after a dialog closes, and the new menu
follows it. Since this work was built, main had gained the five plans of the previous round (#7114, #7119, #7120, #7123
and #7127), the ten plans of the round before that (#7098, #7100, #7101, #7104, #7105, #7106, #7108, #7109, #7111 and
#7113), a steadier sidebar test, the v0.48.2 release notes, changes to how plans are reviewed, planning text and product
council records. #7101 and #7111 change links and downloads in chats, #7109 changes how localhost links on approval
cards open on Linux, and #7119 and #7127 change the same chat view. All of them still work together. An independent
reviewer compared the five plans with each other and with what main had when this round started. Its one finding was
that some tests in #7130 used an outdated format number, which I fixed. I checked my own later fixes against the other
plans myself. The conflicts were in the TODO list, where I removed only this plan's entry, and in the chat view, where
this plan changed the same places as #7101 and #7119. I kept all the changes.

I fixed three problems in the app:

- In the link menu, the first click was ignored if the pointer had rested on a command long enough for its help to
  appear. When you moved through the menu with the arrow keys, Enter did nothing while the help was showing. The help's
  small arrow touched the menu's border, and Farhelm counted that as the menu being covered. I found this with a test I
  wrote for the next problem.
- In a narrow window the menu can be as wide as the window. A command's help then covered the menu itself, so the
  command was refused. Help now stays away from the menu and is left out when there is no room beside it.
- If you selected text by dragging across a link label and paused on it, the link's address appeared and took over the
  drag. The selection stopped there, so only part of the text was copied. An address that appears just as you press the
  button now goes away once you start selecting, and none appears during the drag. If you let go on a link, its address
  then appears beside the pointer.

I added tests for all three. I also corrected some rule text and comments, removed a small piece of code that the Rust
linter refused, and added to the release note draft that a click before the address appears only shows the address.

The executor had already had the whole change reviewed against the rules. Because it changes a product-wide rule, three
independent reviewers together read all of it again here. They found the drag problem and the covered menu. Two fresh
reviewers then checked my fixes. They found that an address that opened just as you pressed the button could still cut a
selection short, that it could reappear in the wrong place after the drag, and that two related rules were out of date.
I fixed all of that, with a second test, and two more fresh reviewers checked it. They found only one wrong code
comment, which I corrected myself.

A few things remain:

- If you press on a link before its address appears, wait until it does, and then flick onto the address in one quick
  move and let go at once, nothing is selected. Any further movement before you let go selects normally. I left it
  because it takes an unusual gesture, and dragging again works.
- On a Mac, if the list of tunnels failed to load and you right-click a localhost link right after that, the menu can
  offer only Copy link. Open it again to get the other commands. I left it because it is brief and nothing wrong opens.
- On a Mac, the menu's hint starts with "Clicking the link in chat", which reads a little oddly in a menu. I left it
  because the text is accurate and the executor chose it after a wording review.
- No reference screenshot shows the new menu. I left it because the menu is built from parts that have screenshots, and
  its tests cover what it draws.
- As the executor reported, the Antigravity guide still describes the old gesture. I left it because guides are updated
  in a separate docs refresh.

None of these has a TODO entry, so they need one if you want them tracked. I also left three older style warnings,
described with the checks below.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface, the terminal grid, the helm, the
supervisor and the protocol with all five plans in place. All 13,910 that ran passed
(`8d30fc68-ef05-4be2-9724-05f33faab7b5`). It skipped 34 tests that are marked to be run separately, mostly benchmarks
and helpers that other tests start. Two of them need a real Mac.

After that I made the fixes in #7122, #7125, #7128 and #7130 and corrected comments in #7131. I then ran every
supervisor unit test on an x86_64 Linux test machine, and all 3,042 passed (`42abf66e-e6bf-4f08-9dfd-4f2ea651548f`). The
desktop interface and terminal grid tests also ran again on the worker with the final code, and all 7,483 passed
(`d2d703f4-5c5a-4b80-a758-dfdebb60bb0f`). The helm and protocol code didn't change after the first run.

I ran the tests for my fixes and their neighbours on an x86_64 test machine, and all 679 passed
(`4840f2d4-1c5e-4145-80c7-637bd4cc08d0`). With each part of the fixes in #7122, #7125 and #7128 taken out in turn, the
test meant to catch it failed, as it should (`85a69c59-a00a-49fa-aa12-fd456f9dc42e`). One of these tests never finished
and was stopped at its time limit, probably because the app kept redrawing. I didn't try this with the fixes in #7130.

Earlier runs of these tests had failures. In the first (`b2c3f148-286f-4980-8814-0a412139bcc0`), one of my new tests had
a mistake in its setup, and the other found the ignored click described in the notes on the link menu (#7125). In the
second (`52633728-8b63-40b6-ae7f-6fa866e851e4`), a check in one of my tests was too strict. A full run on the worker
(`0ea5e6a2-97f9-4b2f-8245-35ed5491ab25`) had started before I corrected the test of the context meter, and only that
test failed. It passes in the later runs.

All 282 command line and end-to-end tests that I selected passed (`cc8621f9-d4da-45ef-a6a7-63964769cb33`). They ran
before my fixes.

The reference screenshots all match on the final code (`b360a6a3-5cf0-44e4-b71e-34fdd492d2ff`).

The Rust linter passed for the whole project on the final code. I allowed three style warnings that were already on
main: a type with one much larger case (`large_enum_variant`), a roundabout error check in a test (`err_expect`) and a
needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they are unrelated to this work. They have no
TODO entry, so they need one if you want them fixed.

I skipped the remaining end-to-end tests and the installer tests because the unit tests cover the changed parts with
stand-ins for the hosts. I used no live hosts and ran nothing on a Mac because this round's test machines run Linux.

The spec check reported no errors and 369 warnings, all older. The formatting, whitespace, changelog, TODO, instruction
and test delay checks passed. While I was testing, main gained only planning text and TODO entries. After the last test
runs I changed one code comment in #7122.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm \
  -p farhelm-supervisor -p farhelm-proto --lib
cargo nextest run --locked -p farhelm-supervisor --lib
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib
cargo nextest run --locked -p farhelm --bins --test spawn_cli --test e2e \
  -E 'not binary(e2e) | test(direct_agents::) | test(host_creates::) | test(host_tabs::)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
