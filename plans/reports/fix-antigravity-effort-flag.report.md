## What this was about

You reported that starting an Antigravity session with a high reasoning effort made Antigravity CLI 1.5.27 print
`Warning: --effort is not supported for the current model. Ignoring the flag.` while its status line showed
`Gemini 4 Neon (High)`. You asked during planning what was really going on. The planning investigation found that the
flag is spelled correctly, and that Gemini 4 Neon accepts low, medium, high and xhigh effort. Antigravity prints that
warning only when Farhelm starts it with an effort but no model (the session launcher's Model left on Harness default).
That happens for one of two upstream reasons: a race at Antigravity's startup, where its model lookup gives up before
sign-in finishes (it still applies the effort once its models load), or a saved Orchestrator model, which takes no
effort. The investigation also found a real Farhelm bug: two of the launcher's four Antigravity suggestions, Gemini 4
Argon and Gemini 3.8 Flash, are no longer recognized by the current CLI, so picking either started a session Antigravity
refused.

On the planning page you chose to keep an effort allowed with Model left on Harness default and document the caveat,
rather than refuse that launch; to suggest only Gemini 4 Neon, Gemini 4 Carbon and Gemini 4 Hydrogen; and approved the
wording of the two changed Antigravity rules and the new accepted-gap rule.

What the plan did, in one PR:

- The launcher now suggests Gemini 4 Neon (low to xhigh), Gemini 4 Carbon (low to high) and Gemini 4 Hydrogen (low to
  xhigh). Argon and Flash are gone, and so are their short family words (`argon`, `flash`); `carbon` is new.
- An effort with no model still launches Antigravity with the effort and no model, as you chose. The new rule R-GSEYX
  records this as an accepted gap, and the Antigravity docs page gains a bullet under "Gotchas and quirks" explaining
  the startup warning and the Orchestrator case, and that picking a model avoids both.
- The opt-in real-agent drift tests now use Gemini 4 Hydrogen for Antigravity in place of Gemini 3.8 Flash.
- The TODO entry is removed and a changelog fragment is added.

## Things you should know

- A saved template, recent setup or agent request that names Argon or Flash together with Antigravity still passes that
  model, which Antigravity refuses. One that names only the old model, with no agent chosen, is now refused with "needs
  an agent type, and none is chosen", since the model no longer implies Antigravity. This follows the existing rule for
  retired models; nothing migrates old templates.
- The Antigravity CLI 1.5.27 observations behind this are recorded in the root spec history, not in the rule text, so
  the rule does not go stale with the next CLI version.
- No real Antigravity session was started during execution: the drift tests spend real vendor turns and are opt-in. The
  model list and effort ranges come from the planning investigation on 1.5.27.

## Open questions and possible follow-ups

- The spec review noted that the launch-options rule about providers clamping or refusing an effort (R-EGCND, in the
  launch-agent-options product part) could point at the new Antigravity rule. That would be a product-part edit, so it
  was left alone.
- The new rule's summary (your approved wording) calls Antigravity's response to an effort with a saved Orchestrator
  model "a refusal", but the session starts and only the effort is ignored; the rule's detail and the docs say so. A
  one-word follow-up could change the summary to "ignores the effort"; this plan left your approved wording alone.
- Running the Antigravity drift tests once (`run real harness tests` for Antigravity) would confirm Gemini 4 Hydrogen
  with low effort on a real host.

## PRs

- #5217 `fix: suggest the Gemini models current agy accepts for antigravity` — the launcher's Antigravity model
  suggestions and short model words, the drift tests' Antigravity model, the Antigravity rules and their history, the
  docs bullet, the TODO entry and the changelog fragment.

## Checks

Run now, at the final head:

- `python3 -B scripts/spec-for check`: 0 errors.
- `python3 releasing/check-changelog.py format`: ok.
- `dprint check` on the touched files: clean. (A full `dprint check` also flags `TRIAGE_OUTCOMES_ARCHIVE.md`, which is
  unformatted on main and frozen; not touched here.)
- `cargo fmt --all -- --check`: clean.
- `python -B scripts/check-test-sleeps.py`: 0 delays lacking a rationale.

Run during execution, through the recorder:

- `cargo nextest run -p farhelm-helm -p farhelm-proto --lib -E 'test(/^launches::/) | test(/launcher/) | test(/launch::/)'`
  (run 4caa3314): 121 passed, including the changed Antigravity catalog test,
  `catalog_families_match_the_launchers_reserved_words`, `each_catalog_family_has_one_latest_per_harness` and
  `a_retired_catalog_model_requires_an_explicit_agent`. An earlier run of the same selection (c2fae7c5) failed on a
  wrong expected value in the new assertion (it left out the `--mode auto` Guarded adds); the assertion was fixed.
- `cargo nextest run -p farhelm --test e2e -E 'test(/^real_agent_capture::drift::/)'` (run 588f4109): 70 passed,
  including `the_outside_argv_is_the_vendors_own_launch`; the opt-in vendor-turn tests stayed ignored.

Reused: both test runs above cover the final head. The commits after them changed only comments, docs, spec prose and
the changelog fragment.

Skipped: the opt-in real harness drift tests (they spend vendor turns; the plan rules them out), the workspace test
battery, and the website build (one bullet added to an existing page, with no links or headings changed).

## Review gate

- Review gate (Opus 5.5, high effort), two rounds. Round 1 found the wrong expected value in the new test assertion (the
  same failure the first test run showed), that the launcher's option is labeled "Harness default" rather than
  "Default", and an inconsistent capitalization; all fixed. Round 2 found nothing blocking; its low findings (say
  "ignores" for what users see, state the command-line caveat as fact) and nits were applied.
- Spec-compliance review, run three times (on the first commit, then twice on the whole PR after fixes). Final outcome:
  clean. The three approved rule edits match the approved wording, and every must-honor rule complies. Fixed along the
  way: the "Harness default" wording, the test docstring citing R-GSEYX, and R-GSEYX's detail using the summary's word
  "refuses" for the Orchestrator case.

### Landing

#### What landed with it

Nothing reached main between the executor's last rebase of this plan and its landing, apart from the queue's own
bookkeeping, and it was the only plan in this round, so its one PR landed exactly as delivered.

An independent reviewer and I read the change against the rest of main, looking for anything that still relied on what
it removes. We checked:

- **The removed models and short model words.** Nothing in the app, the launcher, its tests, the docs site or the
  screenshot scenes still names Gemini 4 Argon or Gemini 3.8 Flash, or uses `argon` or `flash` as a short model word.
  The remaining uses of "flash" are the GLM family's `glm-flash` and unrelated wording.
- **The session launcher in the desktop app.** It gets the short model words and the model suggestions from the helm
  instead of keeping its own copy, so Gemini 4 Carbon shows up with no change to the app.
- **The real-agent drift tests.** The model-selection test reads the suggestions as they are, so it now covers Carbon on
  its own. The effort test already picked Gemini 4 Hydrogen for Antigravity, so dropping the dead `flash` entry changes
  nothing it runs.
- **Saved templates, recent setups and agent requests.** One that names Argon or Flash together with Antigravity still
  starts, passing the model as a custom one, which Antigravity refuses as before this change. One that names only the
  old model, with no agent chosen, is refused because it needs an agent type. Only a saved template or a
  `farhelm agent create` or `farhelm spawn` request can be in that state: the reviewer found that a recent setup always
  records its agent.
- **The Antigravity rules.** The two changed rules and the new one match the wording you approved on the planning page,
  word for word.

We found nothing that had to be fixed before landing. The spec-compliance review came back clean.

Worth knowing, from the review:

- **The new rule's summary says Antigravity responds to an effort with a saved Orchestrator model with "a refusal".**
  The session still starts, and Antigravity only ignores the effort, as the rule's detail and the docs page say. The
  report already offers the one-word follow-up ("ignores the effort"). I agree it is worth doing, since a reader of the
  summary alone could think the launch fails.
- **The changelog fragment's second paragraph says a recent setup can name only the old model.** As above, only a saved
  template or an agent request can. Release curation rewrites fragments anyway.
- **Two other plans may meet small text conflicts at their next rebase.** `drift-codex-no-daemon-isolation` (delivered
  during this round, so it lands in the next one) touches the same drift test files, and
  `remove-oauth-credential-shipping` (in flight) touches the TODO entry next to the one this plan removed. Neither
  conflicts in what it does.
- **Main has carried a clippy warning since #5120** (an unused method in the helm's notification settings), which makes
  the strict clippy check fail on any branch. It is unrelated to this plan and a candidate for a small follow-up.

#### Fixes made while landing

None.

#### What the landing made untrue in the report

Nothing changed by the landing. The review found one sentence that was already imprecise: the "Things you should know"
bullet says a recent setup can name only the old model; as above, only a saved template or an agent request can.

#### Checks

Run once, on the plan's one PR as it landed (main had gained only queue bookkeeping, and main's tree after the merge
matches the tree these checks ran on). The plan changes the helm's list of Antigravity model suggestions, the short
model words, three drift test files, the Antigravity rules and their history, one docs page, TODO.md and a changelog
fragment, so the checks stay on those:

- `python3 -B scripts/spec-for check`: no errors.
- `cargo clippy -p farhelm-helm -p farhelm-proto -p farhelm --all-targets`, without `-D warnings`, because one warning
  already on main since #5120 (an unused method in the helm's notification settings) would fail that flag. That was the
  only warning.
- The launcher tests in the helm and in its shared protocol library
  (`cargo nextest run -p farhelm-helm -p farhelm-proto --lib` with the filter
  `test(/^launches::/) | test(/launcher/) | test(/launch::/)`), recorded run 39003ea9-0e22-4ddb-a5c1-1a0bd98934a7: 121
  passed, the changed test of the Antigravity model suggestions and the tests that pin the short model words among them.
- `cargo fmt --all -- --check`, the test-sleep check (`scripts/check-test-sleeps.py`), `dprint check` on the changed
  Markdown files and `python3 releasing/check-changelog.py format`: passed.

Reused: the executor's run of the drift tests' own checks
(`cargo nextest run -p farhelm --test e2e -E 'test(/^real_agent_capture::drift::/)'`, recorded run 588f4109, 70 passed),
since the rebase changed nothing in the plan's diff. Skipped: the opt-in real-agent drift tests, which spend real
Antigravity turns; the workspace test battery, since nothing outside the launcher's model list changed behavior; and the
docs site build, since the page gained one bullet with no links or headings.
