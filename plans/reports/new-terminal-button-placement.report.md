## What this was about

A second click on New terminal (+) could hit the new tab's close button and kill the shell, immediately if you skip
session confirmations. Keeping + at the far right prevented that but left it a long way from a short row of tabs. You
chose to move + back beside the last tab and protect the new shell from that click.

## Things you should know

When the tabs fit, + follows the last one. The tunnel pill stays beside the header actions. When shell tabs overflow, +
stays at the right beside the overflow controls. In the narrowest layout everything still scrolls together.

After you click +, move the pointer off the new tab and back to click its ×. Until then the terminal mark has the tab's
name as its tooltip. Tab and Enter work immediately, as do Cmd+W and Ctrl+Shift+W. Focusing × with the keyboard can show
it before it takes clicks. Its help explains how to enable clicking.

The host can still open a shell even if the helm reports a timeout or the host loses the reply. After either error on a
pointer open, the view protects any newly appearing tab under the pointer whose origin is still unknown. If a keyboard
open also creates a tab there, its success reply lifts protection for that tab. If neither reply identifies the tab,
moving off the tab once still works. A tab that exits before it ever appears can leave its ID in memory until the view
closes.

## Open questions and possible follow-ups

At the next docs refresh, update the session tabs screenshot and the description of + and hover close. The full
screenshot run also exposed unrelated SSH sign-in text changes. I left those ten references alone.

## PRs

- [#5772](https://github.com/scode/farhelm/pull/5772/changes) returns New terminal to the end of the fitting tabs.

## Checks run, reused and skipped

- On Linux, all 232 selected tests passed with pinned nextest through the recorder, four slots and no retries
  (12447ecd-a6a6-4e36-bf44-f03bc7ea6d0c). I ran
  `cargo nextest run -p farhelm-gui --lib -E 'test(/^terminal::set::/) | test(/^session_pane::header_tests::/) | test(/^desktop::/)'`
  for layout, pointer and keyboard behavior. The timeout followed by a keyboard open also passed in isolation
  (1781a913-8e57-4dc3-b5eb-4f2c16104ea2). Earlier failures exposed a compile error and incorrect test assumptions about
  header spacing, presses on a confirmation's anchor and the helper's support for a third tab. I corrected them and kept
  the failed runs privately. The plan record lists their IDs. I reused the Linux tests, Clippy and test delay check from
  1d944af9 after changing only Rust comments.
- I reused the full `python3 scripts/check-gui-goldens.py --update` render (0d6c59fa-e0c2-4aa6-806b-b3bd15e13ffd) and
  the six light and dark comparisons for session-toolbar, stop-and-suspend-outcomes and terminal-cut-session-row
  (90504bba-ed67-4a2f-b49b-4c0f5cd9855a) from the layout in 41492888. Later changes affect interactive opens and hover
  help outside these scenes.
- `cargo fmt -p farhelm-gui -- --check`, `cargo clippy -p farhelm-gui --all-targets -- -D warnings`,
  `python -B scripts/check-test-sleeps.py`, `dprint check` on changed Markdown, `git diff --check HEAD^ HEAD`,
  `python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py`, `python3 -B scripts/spec-for check`
  and `python3 releasing/check-changelog.py format` passed. The instructions and spec checks had warnings.
- Linux excludes the macOS title-bar drag and zoom test, so its changes have not been compiled or run on a Mac. I
  skipped the rest of the workspace because this change is confined to the desktop tab strip.

## Review gate

Opus 5.5 at high effort found no blocking defects after the pointer and timing fixes. The spec review identified modal
dismissal, late opens and keyboard replies after a timeout. I fixed those cases and the lost host reply case. The
follow-up delta review passed at 70334e04. Gemini 4 Neon at high effort found no wording issues.

### Landing

#### What else landed

This was the only plan in its round. Since the PR's base, main gained wrapped terminal link underlining (#5767 and
#5769), Muse Code question and shell approval recognition (#5760 and #5763), the drift tests for remote browser
forwarding and endpoint credentials (#5768 and #5764), a terminal host test (#5759), and TODO and queue bookkeeping. The
link underlining work changed the desktop's terminal view and its hover handling, the closest neighbor to this plan's
tab strip.

The rebase's only conflict was in the TODO list: this plan removed its own entry next to one main had added. The landing
kept both changes. A separate review of the PR against what main gained found no interaction. The link work changed how
the terminal grid handles hovering and pressing a link, while this plan changed the tab strip above it. The plan's
tracking of where the pointer goes after New terminal does not stop or swallow the events the link handling listens to.
Neither change touched the other's layout code, golden scenes or test helpers.

That review also looked for over-engineering and found nothing clearly excessive. It noted one optional narrowing. If an
open from a click on New terminal times out or fails with a server error, the shell may still have opened. From then on,
any new tab whose origin is unknown starts with its × hidden until the pointer leaves it once (at once, if the pointer
is elsewhere). This lasts as long as the session's terminals stay open, not just for the first such tab. Clearing it
after the first such tab would be enough in practice, but would save only a little code, and the cost to you of the
current behavior is moving the pointer off a tab and back.

#### The landing's spec review

The spec review ran on the rebased PR, because main had gained code since the PR's base. It confirmed that both rule
edits you approved at planning, New terminal following the last tab until the tabs overflow and the new tab's close
button ignoring the pointer until it leaves once, match your wording and the code.

It found one gap to fix in this work: the behavior just described for a refused open was in the code and its tests but
in no rule. The landing added this sentence to the close button rule (R-Z8SP5), after the wording you approved: "If that
open is refused with a 500 or 504, the shell may still have opened, so until the view closes a newly listed tab that no
reply has named starts the same way; a keyboard open's own reply arms its tab." In plain terms: after a click on New
terminal times out or fails with a server error, a new tab whose origin is unknown gets the same protection, while a tab
opened from the keyboard gets a working × as soon as its open succeeds. A fresh review of just that change found it true
to the code, consistent with the other rules, and not something that needs you, since it only extends the protection you
approved to the case where the reply is lost.

Record-only notes from the reviews, none acted on:

- The user docs page on working in a session still describes New terminal at the right and the close button showing on
  hover without the new-tab exception. The report already lists this for the next docs refresh.
- The added sentence says the protection lasts until the view closes. It actually lasts as long as the session's
  terminals do, and those can be set aside and brought back. The only effect is that a × can stay hidden longer.
- While a click's open still waits for its reply, a tab another client opens also starts protected. No rule says so. It
  is harmless (the × appears once the pointer leaves the tab); no follow-up is suggested unless you want the rule to say
  so.

#### Golden images

The golden comparison on the rebased PR matched the three scenes this plan updated (the session toolbar, the stop and
suspend outcomes, and the terminal row cut from a session). The only differences were the ten SSH sign-in images, whose
references predate the sign-in card's wording change from the SSH connection diagnostics plan
(host-connection-diagnostics). This plan's report also noticed them and left them alone. Refreshing those ten references
is still open and has no TODO entry.

#### Fixes the landing made

The added rule sentence above, verified by a fresh delta review. Nothing in the executor's report became untrue.

#### Checks

Checks run now, on the PR rebased onto the latest main with the landing's rule sentence, which is the tree that landed:
`python3 -B scripts/spec-for check` (0 errors), `cargo fmt -p farhelm-gui -- --check`, `dprint check` on the changed
Markdown, `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
`python3 scripts/check-agents-md.py`, `python -B scripts/check-test-sleeps.py` (no unexplained delays) and
`git diff --check` on the PR's changes. All passed. After the merge, the landing confirmed that main matches the tested
tree apart from the queue's own files.

These ran on an arm64 Linux test machine against the rebased PR before the rule sentence, which changes only a spec
file. Both passed:

- `cargo clippy --all-targets -- -D warnings` (whole workspace).
- The recorder run of
  `cargo nextest run -p farhelm-gui --lib -E 'test(/^terminal::/) | test(/^session_pane::/) | test(/^desktop::/) | test(/^direct_agent::links/)'`
  (run 9de6ad51-9471-4f3e-a8df-e8fa183302ad, 738 passed). This covers the tab strip, the session header, the desktop
  window and the terminal view, including main's link handling.

Run on the landing's own x86_64 Linux machine, on the rebased PR before the spec-only rule sentence: the recorder run of
`python3 scripts/check-gui-goldens.py` (run 5d3a9541-ede6-4ea4-96ea-cf46fc0a855f) failed only on the ten SSH sign-in
images described above; every other scene, including the three this plan updated, matched.

Reused: none of the executor's runs; the runs above repeat and widen its selection on the rebased PR.

Skipped: the macOS-only title bar test, which needs a Mac, as the report says; and the rest of the workspace suite,
since the change is confined to the desktop's tab strip and header.
