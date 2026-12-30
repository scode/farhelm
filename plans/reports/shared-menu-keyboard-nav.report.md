### What this was about

Home and End worked in session menus but did nothing in several other menus and dropdowns. Choosing a quiet hour could
take a dozen arrow presses.

### Things you should know

Home and End jump to the first and last available choices. End in the tab list lands on the last tab so Enter switches
to it. In a prompt setting menu these keys still scroll the explanation.

Type `08` on a quiet-hours dropdown to highlight `08:00`, even when the list is closed. Enter or Space chooses it.
Escape cancels. Pause for more than a second to start a new search. A longer match takes precedence over cycling, so
`00` and `22` work too. The launcher's Host picker uses the same rule. Typing `aa` finds a host named `aardvark`. If no
host starts with `aa`, the second press cycles to the next name starting with `a`.

In a short window the template shortcut menu now scrolls to show the assigned number. If you scroll a highlighted
shortcut completely out of view, Space leaves it alone. Enter still confirms an explicit arrow selection.

### Open questions and possible follow-ups

The Host picker still lets Space choose a host if you scroll it out of sight and press Space without typing again. I
left that pre-existing behavior for a separate review. Focus stays on the Host button, so fixing it requires a separate
check of which rows were visible when the user pressed Space. Typing another matching letter now brings the host back
into view.

I recommend stopping here for menus. Sharing navigation kept the tab list's special behavior in one place. The remaining
keyboard reports concern other controls. For a next step, check whether a keyboard user can expand a failed agent
command and read its output. That needs separate work on the transcript, where choosing a shortcut depends on how focus
moves through the conversation.

### PRs

- [#7411](https://github.com/scode/farhelm/pull/7411/changes) makes Home and End work across menus and dropdowns.
- [#7415](https://github.com/scode/farhelm/pull/7415/changes) adds dropdown typing and shares matching with the Host
  picker.

### Checks run, reused and skipped

All 1,132 selected GUI tests passed on `7f895b5e`. They covered focus, scrolling, early keys and cancellation, including
a 720 × 560 window with wrapped template names and screen-reader focus. I reused that run outside the Host picker
because only its scrolling and tests changed afterward. All 21 selected launcher host tests passed on `4fc393b0`,
including the doubled prefix after scrolling. Both runs used the test recorder and filtered
`cargo nextest run --locked -p farhelm-gui --lib`. The plan log has the full IDs for `bcb9fa2a` and `8eb375c1`.

Formatting, spec and test-delay checks passed. I reused the changelog, TODO and instruction checks because their inputs
stayed the same, and the 120 GUI lint demonstrations from `96c2b294` because the lint policy and dependencies stayed the
same. Clippy passed on the final GUI tree with the same warning locations. Treating warnings as errors failed on an
untouched protocol enum. The GUI alone had four warnings identical to the base. I left those unrelated types and tests
alone.

I skipped backend tests because the commands sent to the helm are unchanged. The GUI tests check what the helm receives
and measure the visible rows directly. I skipped screenshots because the change concerns where focus and scrolling end
up after a sequence of inputs.

### Review gate

Independent review caught a mismatched Greek final sigma and a shortcut menu that could hide its last option. Spec
review also found ways to activate hidden rows. The shortcut menu now ignores Space on a hidden row. I also corrected
the summaries of the keyboard rules. Independent delta reviews verified the changes through `4fc393b0`, including the
reveal after a second matching letter. I skipped the wording review because the stack changes no in-app wording.

### Landing

The Host picker caveat above is fixed. Type `aa` to highlight `aardvark`, scroll it out of sight, then press Space or
Enter. Neither key chooses it. Enter still accepts a choice you made with the arrow keys, even if you scrolled it away.
Typing another match and immediately pressing Space works even before the list redraws.

I also fixed a case in Settings → Voice. Connect a microphone called Desk while Settings is open and type `d` on the
closed microphone dropdown. Desk could appear in the list while System Default stayed highlighted. Enter would then save
the default. The first key now searches the refreshed list.

This was the only plan in the round. Main had changed microphone labels, template scrolling, host retries and dismissal
of session notices. Both independent checks of how the changes fit together caught the microphone problem. The full spec
review caught the hidden host choice. Fresh reviewers checked both fixes and their tests against the affected rules. The
other changes on main leave menu focus and activation intact. I kept both sets of completed work in the TODO and effort
lists and adjusted the release note formatting.

The SSH worker was unavailable. I ran the GUI checks on an x86_64 Linux boat through the test recorder.

- On `d96736b8`, 4,802 tests passed with `cargo nextest run --locked -p farhelm-gui --lib` filtered to menus, focus,
  dropdowns, overlays, launcher, templates, settings, terminal tabs, session controls and voice
  (`f95cfa4c-69f0-44a5-8b72-1d02f16f895d`). I reused that result outside the two picker fixes, the only subsequent code
  changes.
- On `0baf2574`, the same command filtered to microphone settings, dropdowns, typing and host selection passed all 67
  tests (`9a9e27c9-5342-498f-85f7-3c16e6f7ff78`). All 892 pictures matched with
  `python3 scripts/check-gui-goldens.py --jobs 16` (`5eb785c9-cd1c-48fa-a996-9745a37bbc20`).

`git diff --check`, `cargo fmt --all -- --check`, `python3 -B scripts/spec-for check` and
`python -B scripts/check-test-sleeps.py` passed. I reused the passing dprint, instruction, TODO and changelog checks
from `d96736b8` because the repairs changed only Rust. I skipped another Clippy run given the unrelated warnings above,
and backend and native Mac runs because the fixes concern local control state and scrolling covered by the GUI tests. No
in-app wording changed.
