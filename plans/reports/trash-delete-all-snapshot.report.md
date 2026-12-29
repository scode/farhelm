### What this was about

You could see checkout A in Trash, press Delete all and get a question about checkout B if a refresh swapped them. With
the same count and total size you might never notice. Confirming would permanently delete B's folder, including any work
you had not saved elsewhere.

### Things you should know

Delete all across reachable hosts and Delete all on a single host now ask only about the checkouts shown before the
press. If the selection, connection, host name or totals changed, or a required listing is still loading, the press does
nothing. Wait for the current list and press again. Checkouts already being removed stay out of the question. The
existing delay after rows move still applies only to individual row buttons.

The first draft reached the original limit of about 100 lines before it had direct tests for a held click, a pending
read and a host reconnect. Strict Clippy also stopped in unrelated protocol code. The landing monitor approved about 160
lines to cover those cases and allowed two existing warnings for this plan. The final code, comments and tests total 165
changed lines. Both buttons have all three tests.

### Open questions and possible follow-ups

No product decisions remain. I left the large enum variants and unnecessary test clones alone because they are outside
Trash. The approved lint exceptions apply only to this plan.

### PRs

- [#7271](https://github.com/scode/farhelm/pull/7271/changes) keeps both bulk deletion questions tied to the checkouts
  you saw.

### Checks run, reused and skipped

On Linux the recorder ran `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^trash::/)'` with four slots and no
retries. All 91 passed without runtime skips on f64013af0a5f, the same tree as 536c136a3496
(06f9c8c7-5a89-4248-a8cb-498b49b1a762). Both earlier 90-test runs passed before the additional cases. All 91 also passed
in the first expanded run (2e831ca7-312c-458d-99fb-03caccbf2ab6). I reran them after adding the unchanged-list
comparison and avoiding work on unavailable buttons. Rebase brought in template editing, provisioning and hook changes
independent of Trash. Only the triage archive conflicted. I kept both sets of entries.

GUI Clippy passed for all targets with warnings as errors except `large_enum_variant` and `cloned_ref_to_slice_refs`.
Inspection found neither pattern on changed lines. Rust formatting, diff, changed Markdown including the appended
archive entry, changelog, test delays and spec structure passed. I reused the instruction check from 3c368ae7d19c
because no file names, headings or instructions changed afterward. Two unrelated plan citations and 365 existing spec
warnings remain outside the change. Skipped the workspace suite and screenshot comparisons because only Trash input
handling changed.

### Review gate

Independent Opus review found the missing cases. The tests now check that the same click opens a question when the
listing stays unchanged. The whole-stack spec review was clean at 536c136a3496. Skipped wording review because no in-app
text changed.

### Landing

Delete all in Trash now asks only about the checkouts you could see before you pressed it. If the list changed in the
meantime, the press does nothing and you have to press again.

This landed in the same round as replace-readonly-prompt-box, quit-tunnel-warning-timer, rename-preserves-status-loss,
cross-project-sandbox-name and reboot-during-chat-catch-up. None of them touches Trash. Since the work began, main had
also gained clarified documentation, safer uninstall advice, a template editor fix and last round's five plans. One of
last round's plans protects other buttons from the same kind of late change, using the same check. Its report says the
bulk buttons in Trash still used the older check. Both Delete all buttons now use the newer check.

An independent reviewer checked the whole change again. Another reviewer compared it with the other plans and everything
main had gained, and found no conflict. Neither found anything that had to be fixed. I tidied one test and made one code
comment clearer.

**Run at landing.** I ran the tests and the lint on all six plans together, on Linux cloud machines because the test
worker couldn't be reached.

- All 7,768 unit tests of the desktop app passed (`ebb6f04d-38df-4a05-8251-e5531f6ab1d0`). Another 28 aren't part of a
  normal run and were left out. This ran before I fixed the Enter key in replace-readonly-prompt-box and made small
  comment, test and wording corrections in some of the other plans. After those changes I ran the 2,483 tests for chat,
  dictation, hosts and Trash again, and they passed (`470a9c10-bee9-4958-a3e5-0cf8d8b20685`).
- I added one test and extended another for replace-readonly-prompt-box. Both failed as they should when I took out the
  behavior they check (`cf3004fd-32f8-43d3-9290-b445908345cd`).
- The full screenshot comparison matched, also before the corrections, none of which changes what is drawn
  (`37deb710-26d3-4ced-8c09-e27e7fb789d3`).
- All 2,916 helm unit tests passed, with 2 left out of a normal run (`c48481b8-021a-4fd3-a8ec-001da5401b71`). The
  corrections changed only one sentence of documentation there.
- The 98 checks of the script that drives the app for testing passed on the final version
  (`02ee6ec3-e73e-41f3-82bb-f7b0c9440a15`).
- The lint passed for the desktop app and the helm on the final version. I allowed three kinds of warning that main
  already had, because fixing them means changing code these plans don't touch.
- The specification, changelog, instruction, test delay, formatting and whitespace checks passed on the final version.
  The Markdown formatter complains only about older entries in the archive of triage outcomes, which must stay as they
  are.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-gui --lib -E '<chat, session, hosts and Trash tests>'
python3 scripts/check-gui-goldens.py
cargo nextest run --locked -p farhelm-helm --lib
python3 -B scripts/test-gui-agent.py
cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings <3 older lints off>
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** Nothing. The executor's tests ran again as part of the desktop app's unit tests.

**Skipped.** I ran nothing on a Mac. This change is in the shared Trash page and has no Mac-specific part.
