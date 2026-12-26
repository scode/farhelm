## What this was about

A short Tailscale name could select a machine shared from someone else's tailnet. That choice determined whose SSH key
Farhelm trusted and where your sign-in answers went. As agreed at planning, a short name now selects only a machine in
your own tailnet, even if another tailnet has a machine with the same name. For a shared machine, change the saved
address in Host settings to its full Tailscale name or IP. There is no automatic migration.

## Things you should know

- If Tailscale assigns names but Farhelm can't identify your tailnet, short names stop before SSH. Use a full name or
  IP. An assigned name with no tailnet suffix can't establish membership either. Use the IP in that case. On networks
  that assign no names at all, reported hostnames still work except for peers marked as outside your tailnet.
- When a name stops working, the message points to Tailscale's machine list and may show unverified machines reporting
  the old name. A shared machine with that short name appears separately. Farhelm never connects to a suggestion on its
  own. As agreed, even with an alias, these refusals can show candidate addresses to agents as well as to you.
- If a host holds containers or recipe images and Farhelm never recorded its machine and account, you can't edit its
  address. The existing message suggests a rename. That cannot restore a shared machine's short name or help while the
  local tailnet is unknown. The accepted fallback, **Forget this host**, loses Farhelm's records of the host, containers
  and images. It leaves the machine itself alone.

## Open questions and possible follow-ups

No outstanding decision. The plan explicitly kept the existing rename message. I left a pointer for the next docs
refresh about short names and the recovery exception because code plans leave the help pages to that refresh.

## PRs

- [#6782](https://github.com/scode/farhelm/pull/6782/changes) limits short names to your own tailnet and explains how to
  find a replacement address.

## Checks run, reused and skipped

- On the same tree as 07695f2e, recorded `cargo nextest run --locked -p farhelm-helm -E 'test(/tailscale/)'` on Linux
  passed all 43 selected tests with no runtime skips (be318104-e300-4daf-9861-f503b7fa2fe6). These exercise selection
  and refusal text from status fixtures. Rustfmt, dprint, changelog format and test delay checks passed. Instruction and
  spec checks passed with 15 and 379 existing warnings respectively.
- Reused all-target helm Clippy with warnings denied on 56563183. Only message composition changed afterward.
- Skipped live Tailscale, GUI goldens and the full workspace suite. The change is confined to interpreting status and
  composing errors before SSH, with no transport or layout change.

## Review gate

I addressed four Opus findings including how to handle single-label names and how to distinguish ambiguous machines. The
two-part spec review found a missing hint for an unnamed machine when the local tailnet is unknown. I added that case
and a regression test, and an independent delta review passed. I then applied all three Antigravity wording fixes and
verified them locally. They separate lists, label unverified hints and use the name people see in Tailscale.

### Landing

#### What else landed

Three plans landed together in this round, this one last. The others are `host-setup-update-and-uninstall-follow-ups`
(#6778, #6779, #6789, #6790, #6791 and #6792) and `credential-delivery-follow-ups` (#6775, #6781, #6786 and #6787).

Since this plan was started, main had gained `keep-typed-messages` (#6763, #6766, #6769, #6770, #6771 and #6773), the
move of many review findings into the user experience effort (#6796) and a note about an unreliable test (#6799),
besides the bookkeeping of the plans. None of that, and neither of the other two plans, changes how a Tailscale name
finds a machine.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the three plans against each other and against what main gained. They found no bug, nothing that
breaks a rule and nothing that needs a decision from you.

The landing changed nothing in the code of this plan. In TODO.md and in the history of the rules I kept both this plan's
changes and main's.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor for the reasons it gives there:

- If you can't change a host's address because it holds containers or recipe images and Farhelm never recorded its
  machine and account, the message still says that renaming the machine in Tailscale "makes it reachable again". That
  isn't true for a machine shared from another tailnet, or while Farhelm can't tell which tailnet is yours. The plan
  keeps the message on purpose, and the way out is **Forget this host**.
- The website's pages on adding and managing hosts don't mention that a short name only finds machines in your own
  tailnet. A note for the docs writer says so.

From the landing's review, left by me:

- Untested: some self-hosted replacements for Tailscale's own service may put a user's name into the full names of
  machines. Farhelm would then take the machines of other users on the same network for another tailnet's, and their
  short names would stop working. The refusal tells you to use the full name. One reviewer remembers older versions of
  Headscale offering this, but nobody checked. It follows from the rule you approved, so I left it. Nothing tracks it.
- The draft release note no longer says outright that a host saved under a name Tailscale doesn't show for it needs a
  new address. It only says that Farhelm shows where to find the current name. I left that choice to whoever edits the
  release notes.

#### Checks

Checks run now, on the three plans of this round together. What lands is the content of commit 877ea011. Merging gives
the commits new ids. The large runs are from d89b33ed, which has the same code. After those the landing changed only
three texts of rules, so I repeated only the checks of the texts.

On the test worker (Linux on arm64), on d89b33ed:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6410 passed, 19 are ignored by
  design (run b8a8fc1c-079d-4c39-ab82-e501d80dda79).
- `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 tests in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run 65473d45-447b-4e28-ab2d-6fcf240f76d3). Every
  step of the second passed (run 1c813d2a-cbdc-4efb-a1a7-b8888358d1ff).

On two rented cloud machines (Linux on x86_64), both on d89b33ed:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7812 passed, 180 are
  ignored by design (run da9ceaf5-977c-47cf-ac3c-6d626ed34856). The tests of both new database steps are among them, and
  so is the test that builds a real container image. One of those that passed checked nothing, because it needs zsh and
  the machine had none.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  ef2435d8-5bfe-41c0-88fc-ad3a0cbabb5c).

On the development machine:

- On d89b33ed: `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98
  passed (run 0f7c6f14-8ec1-46c4-b809-1fddf60c1a92). `python3 -B scripts/check-gui-lints.py` and
  `python3 scripts/check-crate-layering.py` passed. `python3 -B scripts/spec-for check` had no errors at any of the
  round's 11 commits.
- On 877ea011, these passed: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown formatting) on the changed files, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Skipped:

- A Mac, a real tailnet, real cloud sandboxes and a real host with an older Farhelm. The tests use stand-ins for all of
  them, so the texts for the Mac and the new checks of a host were not tried by hand.
- The project's own on-demand CI. Landing does not require it.
