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
