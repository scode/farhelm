## What this was about

The session launcher could hide characters in a name, forget a choice you meant to save or show a warning about an
intermediate template instead of the settings you'd launch with. Applying a numbered template over a taken name could
also leave you stuck on the refusal.

## Things you should know

- New session names, conversation IDs and session file paths now spell out invisible and direction-changing characters.
  An untouched value retains its original bytes. As agreed during planning, typing `<U+200B>` enters that character. A
  conversation ID or session file path containing it is refused. A tab entered this way as the entire name reaches title
  validation instead of silently requesting a generated name.
- Save as template keeps Approvals checked when a chosen safe default survives an agent switch. This includes choices
  restored from Clone or a recent setup. A passive default stays unchecked. Switching agents still drops a built-in YOLO
  default.
- If the selected host now points to another installation, Save as template warns and refuses to save it with the old
  folder. Uncheck either field, or cancel, choose the host or folder again and reopen the panel. An open panel keeps the
  machine and folder it captured.
- A template reset to a riskier default now shows the red warning with Undo even without switching agents. Templates
  applied from Command use the approvals level the Agent tab kept. A template explicitly choosing the final level
  suppresses the warning. Undo restores the whole draft and discards pending folder listings and checkout previews.
- After several templates the notice explains the choices you lost, including a model or effort lost on a round trip. It
  leaves out an approval change already explained in red.
- Switching from exact `docs` to numbered base `docs` asks again and can advance to `docs-2`. Reapplying that base keeps
  its number for the same host and repository. A late refusal can't advance a new search just because the names match.

## Open questions and possible follow-ups

- A review found a pre-existing case where a batch that only switches hosts away and back before redraw can reuse a
  pending checkout preview. An old refusal could skip a name that has since become free. This plan covers changes to the
  name or its numbering policy. I left changes to host-only switches out because they affect preview behavior
  independently of naming.
- Searching for another agent by hand from Command can still switch Guarded to YOLO with only a plain notice and no red
  warning or Undo. A template sequence launched without the form can still lose effort or approvals without a notice.
  The plan explicitly leaves these two cases in the feedback queue because it covers applying templates in the open
  form.

## PRs

- [#6811](https://github.com/scode/farhelm/pull/6811/changes) shows hidden characters in names and conversation fields.
- [#6814](https://github.com/scode/farhelm/pull/6814/changes) keeps safe approval choices and refuses mismatched
  machines and folders.
- [#6817](https://github.com/scode/farhelm/pull/6817/changes) warns on riskier defaults and explains lost choices.
- [#6826](https://github.com/scode/farhelm/pull/6826/changes) restarts numbering when an exact name becomes a template
  base.

## Checks run, reused and skipped

- On Ubuntu 24.04 x86_64, recorded
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(launcher::) | test(templates::)'` with four slots and no
  retries. All 1,438 passed at `2692b203` (run `2c027cd0-3f46-4c45-8b3a-2344ca4519e0`). The launcher and template
  screenshot comparisons passed there too (`check-gui-goldens.py`, scenes `launcher-*` and `template-*`, run
  `86f21459-50d0-4e10-acb4-d8c8b7ccd448`). Reused for unchanged behavior after two notice edits. At `3e3d05c0`, all 76
  `templates::apply_tests::` tests passed (`e3ce4ead-a25b-483d-a209-9bea2111464a`) and the same screenshot comparisons
  passed again (`9e98c246-cb9c-4f6c-9815-271a32693bef`).
- Earlier save tests assumed the wrong request ordering and checked a stale frame after reopening. Retained runs
  `fc5b052f-0b40-4e72-b9b0-9343d4f418a3` and `061a1b99-79c9-43ec-be24-e451fe02ad6e`. Corrected the fixtures and verified
  the focused case (`d753c3d6-3daa-4b3a-bfe9-e9b92b812deb`) and 160 related tests
  (`346d91f6-00a2-41d1-9ff8-5524f006e508`).
- Checked the diff, Rust and Markdown formatting, spec structure, agent instructions, changelog format and test delays.
  No errors. The spec and instruction checks still report unrelated warnings.
- Skipped the full workspace, live-agent and native macOS runs. These changes concern desktop form logic and rendering.
  The focused Linux checks don't establish native Mac behavior.

## Review gate

Opus at high effort reviewed each PR. I addressed the findings, including how a stale save refusal clears and which
template changes the launcher explains. The individual spec reviews led to local wording corrections and follow-up
reviews of the notice and numbering fixes. Three reviewers checked the full stack. Their two findings about
whitespace-only titles and pending Browse replies were fixed in the owning PRs and verified by a two-part delta review.
Gemini 4 Neon at high effort reviewed the in-app wording. I applied both suggestions to the notices and verified the
text changes locally.

### Landing

#### What else landed

Four plans landed together in this round, this one last. The others are:

- `slash-menu-keeps-the-pick` (#6812 and #6821)
- `returned-prompt-missing-file-row` (#6823)
- `recent-agent-views` (#6818)

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `container-host-and-lifecycle-follow-ups` (#6788, #6795, #6798 and #6808), `config-transfer-follow-ups` (#6780, #6793
  and #6804), `file-transfer-errors-and-banners` (#6785, #6794, #6803 and #6806), `template-validation-and-stacking`
  (#6801, #6807 and #6810) and `atomic-template-rename` (#6805 and #6809).
- `ignore-remote-shell-startup-banners` (#6776, #6784, #6797 and #6800) and `tensorlake-snapshot-and-setup-follow-ups`
  (#6777, #6783 and #6802).
- the last three changes of `credential-delivery-follow-ups` (#6781, #6786 and #6787) and `tailscale-short-name-scoping`
  (#6782).

Three of last round's plans changed the same form and the same templates, so this plan needed the most care:

- **Save as template** now refuses in this order: a bad or missing new name, then a host and a folder from different
  machines, then a setting that can't work, then a name that is taken.
- Stacked templates keep main's combined answer about YOLO, and their notice is this plan's, about what you really lost.
- `farhelm agent template edit` now refuses an edit that leaves settings that don't fit together. The rule that says so
  sits beside this plan's rule on the red warning, and both are kept.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the four plans against each other and against what main gained. They read the version with the
changes above. They found no bug and nothing that needs a decision from you.

Two of them named no fix. The third found one sentence in the rules that this plan had made wrong. It said that Undo in
the red warning brings back the form from before the agent switch, but a template can now cause that warning without a
switch. The sentence now covers both, and names the plan's test of it (#6817). This changed the rule's text only. I
checked it against the code myself, and nobody else reviewed it.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

From the report:

- If templates move the form to another host and back at once, the launcher can reuse a check of the checkout's name
  that was still under way. The worst that happens is that it skips a number that has just become free. The rules say
  that a change of host must drop such a check, so this is a bug and not a choice. The executor left it because main
  already did this and it has nothing to do with naming. Nothing tracks it.
- Searching for another agent from the Command tab can still turn Guarded into YOLO without the red warning. Templates
  that launch without opening the form can still drop an effort or an approvals level without saying so. The plan itself
  left both out, and both have findings that wait for triage.
- Nobody tried this on a Mac. The executor ran only on Linux and skipped the Mac because the changes are in the form's
  logic and drawing. The landing didn't try one either.

Found by the landing's reviewers:

- The website's page on agents says that the red warning appears when you switch agents. It doesn't mention templates.
  Only a docs refresh may edit that page, so the landing left it. Nothing tracks it.

#### Checks

Checks run now, on the four plans of this round together. What lands is the content of commit c9127fb9. Merging gives
the commits new ids. Commit 348c726b is the version the reviewers read. After it, the landing changed only comments in
the code, rules, two draft release notes and four findings that wait for triage, so the runs on it still count.

On the test worker (Linux on arm64):

- On c9127fb9: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6538 passed, 19 are
  ignored by design (run c212ddd0-7033-4ed3-8c91-90d471f14749).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed. Both had also passed on
  348c726b, with 6538 tests (run 79570152-6ea2-4c8c-ba29-89754b32a3d8).
- On 348c726b: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  c15018fc-2fe2-456e-bd3e-8de53cfc2d5f). Every step of the second passed (run d2b84c06-57bf-4688-a68a-1a2c2488f158).

On two rented cloud machines (Linux on x86_64):

- On 348c726b: the app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  894fcd4f-7210-487f-b6ca-f9c36026ff6a).
- On 348c726b: the unit tests of the areas the plans touch, `cargo nextest run --locked -p farhelm-gui --lib` with a
  filter; 3992 passed (run d049cd36-dc37-4e25-a86d-f40da8da172e).
- On c9127fb9 with a temporary change to one test, which does not land: the trial behind a leftover of
  `returned-prompt-missing-file-row`, a form in a very small pane beside a failed upload. It failed on the button that
  is out of view (run bad3283a-ec5b-42f0-9ae7-c323d39130e4). Three earlier attempts never got that far, because the
  trial itself was wrong (runs 3fb06a04-8ea1-45aa-89f7-2d7ffb2c74da, 4367a583-1e4d-4d13-ab96-c89942e595cd and
  dc331fe6-8104-4c41-889e-51af86b23cd3).

On the development machine, on c9127fb9, these passed: `python3 -B scripts/spec-for check` (0 errors) at each of the
round's 8 commits, `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
4aaceb34-e39d-4dd8-9da9-4e9d7e2ae3c7), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter. The
archive of triage decisions is left out of the formatting check, because it already fails that check on main.

Reused:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, from the last round, on
  commit 894dab9f (7928 passed, 180 are ignored by design, run 722e4c5f-7d41-4afa-a8fe-7f93f7578e60). One of those that
  passed checked nothing, because it needs zsh and the machine had none. The run still counts because main changed only
  plan files after that commit, and outside the app the four plans change only one comment in the code.

Skipped:

- A Mac, a real agent and a real screen reader. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
