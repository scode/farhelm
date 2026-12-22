## What this was about

Settings can export your configuration to a file and import it on another machine. Before anything is replaced, Farhelm
opens the file and shows what it holds. A small, maliciously crafted file could make the app allocate gigabytes of
memory at that point and crash, before any confirmation appeared. The size limits on the file's contents did not help:
the archive format allows extra records that describe the file after them (long names and similar), and the archive
library read those records into memory whole before Farhelm saw them.

Triage confirmed the problem and recorded it as a code fix without a question, because the rules already require these
limits. On the second planning page you agreed that Farhelm should refuse such records outright, and accepted that a
configuration file repacked with an ordinary archive tool can then be refused.

What the plan did:

- A configuration file with any such extra record is refused at the record, without reading its content.
- As a second limit, a file that would unpack to more than the largest valid export (about 128 MiB) is refused at that
  point, whatever it holds.

Both use messages the app already had. The first says "this configuration file holds something other than plain files",
the second "this is not a Farhelm configuration file".

## Things you should know

- **Repacked files can be refused.** If someone unpacks an exported file and packs it again with an ordinary archive
  tool, the result may contain these records, and Farhelm refuses it. Farhelm's own exports never contain them, so
  exported files import as before. The changelog draft says this.
- **The second limit is a backstop.** With such records refused and each of the two files inside already limited, no
  file we know of can reach it. It is tested on its own, but no test would notice if the import stopped using it. I left
  that gap because the earlier checks refuse every file I could construct before it reaches this limit.

## Open questions and possible follow-ups

- The written rule does not yet say outright that a repacked file can be refused. I left this out because the queued
  plan `config-bundle-snapshot-cap-invariants` already carries that wording. If that plan is dropped, the wording still
  needs a home.

## The PRs

- [#5969](https://github.com/scode/farhelm/pull/5969/changes): limits what an imported configuration file can unpack to.

## Checks

Run:

- All 38 configuration file tests in the helm, which include exporting and importing again: all pass (run
  `c02d62e4-c95c-40d5-8f83-e1547a064862`). Only a test comment and the PR number in the triage record changed after it.
- The tests of the new behavior with the refusal of extra records switched off: the two that open a crafted file fail,
  as they should, and the separate test of the second limit still passes (run `60549996-e4dc-4c64-9c96-5cd0e0086126`).
- Clippy for the helm, formatting, the test delay check, the changelog format check and the spec tree check: all pass.

Skipped: the rest of the test suite, because the change is confined to unpacking a configuration file.

## Review outcome

- **Code review** (Opus, high effort): nothing that had to change. Its four optional suggestions, about one small
  safeguard and wording, were applied.
- **Spec review:** reviewed clean, in two complete parts, then one test comment was corrected locally. No rule text
  changed. The rule on opening configuration files now cites the two new tests.
- **In-app wording review:** skipped, because no user-visible in-app text changed.

### Landing

#### What else landed

This plan landed together with nine other small fixes, in this order: interrupted clicks on terminal links
(`terminal-non-left-outside-press-cancel`, #5966), link and file previews that must be on screen first
(`osc8-file-disclosure-presentation-wait`, #5965), the pause before a permission request takes an answer
(`ask-bar-covered-guard`, #5961), the slash menu's pick after a mouse click (`slash-pick-mouse-down-preserve`, #5957),
Tab in the slash menu (`slash-tab-unseen-moved-default`, #5960), hidden carriage returns (`layout-lines-keep-lone-cr`,
#5962), agent commands that share an ID (`acp-duplicate-call-id-isolation`, #5958), malformed diffs
(`acp-diff-non-string-text-reject`, #5959), unreadable command details (`acp-malformed-tool-call-field-parse`, #5963)
and the size of an imported configuration file (`config-bundle-unpack-oom-cap`, #5969). Since the oldest of these
branched, main had also gained tables in agent replies (`direct-agent-reply-tables`, #5922 to #5951) and three fixes to
held clicks and look-alike command names (#5954, #5955, #5956).

None of the other changes touches configuration files.

#### The landing's review

Two reviewers checked the rebased change against the specs, each with half of the rules, and for bugs. Another checked
how the ten plans and the recent changes on main work together. None found a problem in the code or the rules. My rebase
had left a stray blank line in this plan's record in the archive of triage decisions, which I removed.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
them.

#### Checks

Checks run now, on Linux, on the round's ten plans together. The code that landed is the same as in commit 10eb10f8,
called the landed version below. The commits on main have other IDs.

On the landed version:

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 4966 passed in all (runs 758880ac-18b5-4d58-ab99-001f1ce7ca22 and 4b456ea0-1723-4337-8029-8090f27dcd47).
  The 4 other tests in the suite are ignored by design.
- The new test for an opened line that becomes a table's heading row, with its fix taken out on purpose: it fails, as it
  should (run 69d18d2b-5de1-4527-bb56-d991ee7784f2).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, on a boat sandbox, passed.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Just before the landing's last fixes, which changed the app's code in one place (how an opened line of a table is
remembered) and otherwise only texts:

- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2557 passed (run e8a91eec-4e6e-4bfa-92b6-f392003fb2ee). The 13 others are ignored by design.
- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2337 passed (run
  4c7a5a7c-fc8f-4d0b-92e8-e7c7f0ee8802). The 2 others are ignored by design.
- The desktop app library suite as it was then: 4965 passed (runs 4cd4e951-3d52-46c5-8831-31c2fb4efcc8 and
  f844f191-db68-4208-aa2f-6afe59fa7c3d).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py --scene '*direct*'`, which compares every direct session scene with its
  reference picture: all match (run 756c1fbe-2df5-4618-883a-537e30b5b897).

These were not repeated, because the last code change affects only which lines of a reply stay open, and the desktop
suite covers that.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The reference pictures of other parts of the app, because nothing there is drawn differently.
- The end-to-end, installer and provisioning tests, because the changes are inside the desktop app, the part that runs
  directly integrated agents and the reading of a configuration file, and the library suites cover those.
- Real agents and a Mac. The landing has no Mac, and a real agent can't be made to send malformed data on request.
- On-demand CI. Landing does not require it.
