## What this was about

Nine findings from trailing reviews said that text people or agents rely on had drifted from what Farhelm does. A few
were user-visible: the installer told a first-time user to look for **?** "at the top of the sidebar", where it is not;
`farhelm supervisor --help` and `farhelm agent rename --help` showed spec rule IDs and internal names; the help for
**Skip session confirmations** in Settings said every Delete acts on the first click, though two kinds of single-session
Delete still ask; and a few docs pages had stale sentences (which hosts an agent's workspace-trust switch covers, a
Linux-only clause in Paste via File Upload). The rest were code comments and the desktop parity checklist: comments
citing the wrong rule, quoting retired spec wording, calling settled rules open questions, or describing removed
features. The risk there was that the next person or spec reviewer trusts a comment that is wrong, and in one case
undoes a deliberate safeguard (sandbox and container host deletions starting on Cancel).

You triaged all nine on 2026-12-12 as fixes, asked for this plan to run early so later spec reviews see the corrected
citations, and at planning approved word for word the product-rule texts the plan needed: the Skip session confirmations
help rule (R-0CP42), the two focus rules on which button a deletion question starts on (R-YNKQ8, R-4PAGG), and the
template-editor escaping rule (R-FFS9P), widened to cover every text field of the template editor. Each finding became
one PR. Each one fixes what its finding named, removes the finding from the review queue, and moves its triage outcome
to the archive.

Execution found one behavior gap behind the R-FFS9P widening, and that added a tenth PR. The planning question said the
template editor already escaped invisible and direction-changing characters (zero-width spaces, right-to-left overrides
and the like) in every text field. One field never did: the flags box of the **Custom** approvals choice, where a
template keeps its own permission flags for the agent. It showed stored flags as typed, so a hidden character there
stayed hidden. An agent can write a template's custom flags through the helm, and the security rule on host text
(R-07RYQ) says such text is shown escaped wherever it appears, so this was the one place in the app where flags an agent
chose could look different from what runs. The plan blocked twice on this (see "Things you should know"); the second
answer was to close the gap here. PR 10 makes the flags box behave like the editor's other fields: stored flags holding
such a character are shown escaped and read-only, kept unchanged through saves that change other fields, and replaced by
removing **Approvals** and adding it back. It carries R-FFS9P's widening.

So three PRs change the app or the command line. PR 02 rewords the Skip session confirmations tooltip and help: the help
now says that deleting a single session with shell tabs open, or any sandbox or container session, still asks, besides
the YOLO, host and trash questions it already named. PR 04 rewords the installer's closing feedback hint and the two
`--help` texts. PR 10 changes the template editor's Custom flags box as above. PRs 01 and 03 change docs pages.
Everything else changes rule text, code comments, the desktop parity checklist, or adds tests.

## Things you should know

- **This plan blocked twice, and the landing monitor answered both for you.** First block: R-FFS9P's approved text
  promised escaping in every template editor field, but the Custom flags box never escaped. The monitor chose to make
  the rule name the flags box as an exception and leave the code alone. Second block: that answer rested on the belief
  that only typing or pasting could put hidden characters in custom flags; in fact an agent can store them through a
  template create or edit request, and the helm accepts any character there but NUL, so the exception would have written
  a hole into the host-text security rule. The monitor's second answer replaced the first: fix the flags box in this
  plan (PR 10), keep your approved R-FFS9P text, leave R-07RYQ unchanged, and do not add a save refusal. The monitor
  recorded those calls in TODO.md's "Plan decisions to revisit", and PR 10 removes the entry for the first answer, which
  the second replaced.
- **PR 10 does not refuse new flags with hidden characters.** You can still type or paste such flags, and an agent can
  still store them; the editor now shows them escaped. Refusing them at save, the way Farhelm already refuses such
  characters in commands and session names (R-MHSFN), was left out per the second answer, since it is a new refusal
  agents and people could hit.
- **R-FFS9P's summary goes beyond your approved text.** The approved summary promises escaping "in any editor text
  field", with raw values kept through unrelated saves. A custom agent's model and effort are single words of lowercase
  letters, digits, hyphens and underscores, so saving refuses such characters there; the model box still shows them
  escaped, but the effort box does not escape them at all. That is not the hole PR 10 closed: the helm runs the same
  check on every template it saves, whoever writes it, so a custom agent's model or effort can never be stored holding
  such a character, and the effort box never has one to show. The second answer asked for the effort note in the rule's
  detail; a spec review found the model's refusal was missing too. Both are now in the detail and in the summary's
  closing parenthetical, so the summary stays true when read alone. It now ends: "(R-MHSFN still refuses saving commands
  and session names with such characters, as saving does for a custom agent's model and effort, whose effort box does
  not escape them)". The detail lists every escaping field: template name, session name, command, resume command, model,
  wrapper prefix, folder or repository, custom permission flags and initial prompt.
- **Three changelog entries.** PR 04 adds a `fixed` fragment for the installer hint and the cleaned `--help` text. PR 10
  adds a `fixed` fragment for the flags box. PR 02 edits the existing unreleased fragment for the terminal-tab shortcuts
  (whose curation caveat said the help still omitted the open-tabs exception) instead of adding a second one, as the
  plan said. The plan's "no release note needed" was about release curation; the repository still gives every `fix` PR
  its fragment.
- **The Settings screenshots changed.** PR 02's longer help text changed the Sessions section of Settings, so its two
  reference screenshots that the desktop tests compare against (light and dark) were re-captured and published. Only
  those two changed.
- **The Skip session confirmations help is chosen by the provider wording module.** The new help names sandbox and
  container sessions, which are provider terms, and the repository keeps provider wording in one module where adding a
  provider fails to compile until every such sentence names it. A spec review caught the first version spelling the
  words out in the Settings code, so PR 02 now takes the sentence from that module.
- **Three module rules were worded by the plan, not by you.** Besides your approved texts, PR 06 widens two desktop and
  helm module rules, under your triage decision: a reset of the window's connection forgets a terminal text size step
  the helm has not answered yet (R-KG94Z), and each accepted session-list query replaces the whole previous query, so a
  field it leaves out goes back to its default (R-EJKGK). The planned R-EJKGK text listed a "cap" among the fields that
  reset; the query has no such field (the list's cap is fixed), so the word was dropped. A new helm test pins that an
  omitted filter resets. Their history entries credit your triage decision, not a planning approval. The third is the
  older session-list query rule (R-HEVXV), which said a command sets the list's cap; PR 06 corrects it, also under your
  triage decision, because no command sets it: the cap is fixed.
- **Two rules gained a detail sentence beyond their summary text** (yours for R-4PAGG, the plan's for R-KG94Z). The spec
  reviews found that R-4PAGG's and R-KG94Z's details did not mention what their new summaries promise. Each detail now
  repeats it in one sentence, and R-4PAGG's detail heading now reads "Unexpected risk and disposable host deletion start
  on Cancel". The summary lines are unchanged.
- **Some Settings deletions that start on Cancel follow no rule.** Deleting a leftover container or sandbox (Settings →
  Containers and Tensorlake), a recipe, or a custom agent starts its question on Cancel. None of them is a host, so
  R-4PAGG does not cover them; their comments now say the module chose to follow R-4PAGG rather than citing it as the
  reason.
- **Docs pages changed:** the agent pages for Codex, Muse, Pi, Antigravity and Claude, and Start a session, now say the
  workspace-trust switches cover local hosts, SSH hosts and persistent hosts you create with **Add host**, and the
  Antigravity page adds that a session in its own sandbox or container trusts the workspace whatever the switch says.
  Settings now says deleting a single session with shell tabs open, or a sandbox or container session, still asks (it
  used to promise a question for any session with tabs open, though deleting several marked sessions at once follows the
  switch). Work in a session's Paste via File Upload paragraph lost its Linux-only clause.
- **One record needed nothing.** Of the 27 misattributed-citation records PR 06 covered, one (the Stop rule credited
  with another rule's acceptance) had already been fixed on main by #5330.

## Open questions and possible follow-ups

None of these blocks anything. The first already has a TODO entry; none of the others seems worth one unless you want
it.

- Refusing new custom permission flags that hold hidden characters at save (left out of PR 10, see above) is recorded in
  TODO.md's "Plan decisions to revisit" by the landing monitor.
- The spec check limits each spec file's size, and a file over its budget needs a recorded allowance. The allowances
  this stack adds (the templates product part, and the helm's UI channel and the desktop terminal module rules files)
  are just over their budgets; trimming or splitting those files would remove them. Two older allowance reasons there
  quote byte figures that are now slightly low.
- Small wording leftovers the spec reviews noted for the record, none of them wrong enough to fix here:
  - The templates rule that checks a custom agent's model (R-HBESS) does not mention the effort, whose refusal is now
    stated only in R-FFS9P, and another templates rule (R-72V1B) and a code comment still call model text unrestricted,
    which is too broad for custom agents.
  - The Launch templates docs page says hidden characters in a template's fields show as visible codes; a custom agent's
    effort box refuses them at save instead.
  - A few comments and a parity-checklist line paraphrase the "starts on Cancel" focus rule loosely (the launcher's
    sandbox question, the parity checklist's launcher page), and the approvals card's model code still spells out
    provider words that the provider wording module would normally own.
  - Optional tests: one pinning the Skip session confirmations help text, one pinning that the flags row under a
    read-only Custom flags box draws a hidden character escaped, and one pinning that a custom agent's model holding a
    hidden character is both read-only and refused at save.

## PRs

- PR 01 [#5390](https://github.com/scode/farhelm/pull/5390/changes): agent docs say which hosts the workspace-trust
  switches cover.
- PR 02 [#5392](https://github.com/scode/farhelm/pull/5392/changes): Skip session confirmations' help names the Deletes
  that still ask (R-0CP42 detail, Settings docs, goldens).
- PR 03 [#5393](https://github.com/scode/farhelm/pull/5393/changes): Paste via File Upload docs lose a stale Linux
  clause.
- PR 04 [#5394](https://github.com/scode/farhelm/pull/5394/changes): the installer's feedback hint points at the foot of
  the navigation rail, and two `--help` texts lose rule IDs.
- PR 05 [#5396](https://github.com/scode/farhelm/pull/5396/changes): six comments stop calling settled rules open
  questions.
- PR 06 [#5397](https://github.com/scode/farhelm/pull/5397/changes): rule citations point at the rules that state them,
  with the rule edits (R-YNKQ8, R-4PAGG, R-KG94Z, R-EJKGK, R-HEVXV) and the new helm test.
- PR 07 [#5398](https://github.com/scode/farhelm/pull/5398/changes): the parity checklist retires the subscription-login
  cases.
- PR 08 [#5399](https://github.com/scode/farhelm/pull/5399/changes): in the supervisor code that runs agents Farhelm
  talks to directly rather than through a terminal, a lookup's doc comment moves back onto its function.
- PR 09 [#5400](https://github.com/scode/farhelm/pull/5400/changes): in the same code, the comment on why such an
  agent's ready event follows its first prompt covers both kinds of agent.
- PR 10 [#5423](https://github.com/scode/farhelm/pull/5423/changes): the template editor shows hidden characters in
  Custom permission flags escaped and read-only (R-FFS9P widened, editor tests, changelog fragment).

## Checks run, reused and skipped

Run:

- `python3 -B scripts/spec-for check` at each PR that edits a spec file or manifest and at the tip: 0 errors and 238
  warnings, none naming a file this stack touches.
- `cargo fmt --check` for the crates each PR touches, and `dprint check` on each PR's changed Markdown, MDX and JSON
  files: clean. `TRIAGE_OUTCOMES_ARCHIVE.md` was checked only for what the stack appends, since its older records are
  already unformatted on main.
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings` (PRs 02 and 10 change desktop code): clean.
- Through `python3 scripts/record-test-run.py`:
  - PR 02: `python3 scripts/check-gui-goldens.py --update`, run `2a1507d5-1743-46f0-adc4-9eafd7151849`, exit 0; only the
    two Settings Sessions images changed, and they were published.
  - PR 04: `cargo build -p farhelm && bash scripts/test-install-sh.sh --farhelm target/debug/farhelm`, run
    `32ed2917-502a-4422-8d5a-665932cf22b6`: 557 checks, 0 failed (after `sh -n` and `shellcheck`, clean). The built
    binary's `farhelm supervisor --help` and `farhelm agent rename --help` were read and show no rule IDs.
  - PR 06: `cargo nextest run -p farhelm-helm --lib -E 'test(an_accepted_session_query_resets_the_fields_it_omits)'`,
    run `a644b6a3-c659-4ae2-a1fe-5fc4b0939fac`, 1 passed.
  - At the tip (PRs 02 and 10):
    `cargo nextest run -p farhelm-gui --lib -E 'test(/^templates::/) | test(/^settings::/) | test(/^environment_ui/)'`,
    run `25ad4d58-0455-411a-80ed-3d41268f5bff`, 646 passed, after every review fix to those PRs.
  - At the tip, PR 02's Settings screenshots: `python3 scripts/check-gui-goldens.py --scene 'settings-sessions*'`, run
    `5b8033ab-7cd9-40d1-91f5-81d3199268e8`, no change, so the published images match PR 02's final help text.
  - PR 10 negative control: with the flags box's read-only answer forced off, the new editor test failed as expected
    (run `285dad27-9df1-45a2-bb4b-69f21adaf3f4`); with the fix restored it passes in the tip run above.
- Outside the recorder: `cargo check --tests` for the helm, proto, common and desktop crates (PR 06).
- `python3 -B scripts/check-test-sleeps.py` (PRs 05, 06 and 10 touch tests): 0 delays without a rationale.
  `python3 releasing/check-changelog.py format`: ok. `python3 scripts/check-agents-md.py` (PR 06 renames a rule heading,
  and the stack deletes files): 0 errors, its six warnings predate the stack.

Reused:

- The templates dialog golden, `python3 scripts/check-gui-goldens.py --scene templates-dialog`, run
  `95bf1c69-0de2-48d8-878c-b6de558074f0`, no change. It ran before PR 10's last review fixes, which reword comments and
  rule text and move one value into a shared helper without changing what the editor draws.

Skipped:

- Clippy for the command-line and helm crates: PR 04 changes only `--help` strings there and PR 06 adds one helm test,
  which `cargo check --tests` and its own run cover.
- All other Rust, desktop, installer and provisioning tests: apart from the tests above, the stack changes comments,
  docs and rule text, and PR 10's change is confined to the template editor, which the selection above covers.
- The docs website build: the page edits are prose inside existing paragraphs with no new link, anchor or heading.

## Review gate

- Every PR had a single fresh-context Opus review at high effort, and PRs 02, 06 and 10 had another after their last
  changes. None found anything blocking, and their notes were applied. Among them: the PR 10 review asked for a check
  that typing never lands in another field, one shared source for the escaped box and the words under it, and plainer
  changelog wording; the PR 02 review caught a comment overclaiming what the compiler enforces, and the Settings docs
  page's provider order; the PR 06 review asked for its archive note to say plainly that the R-FFS9P part of the finding
  is fixed in PR 10.
- PRs 01, 02, 06 and 10 edit spec files or manifests and had their own spec-compliance reviews.
- The whole stack had a spec-compliance review in three parts, then two more over the changes made after it. The first
  found R-FFS9P silent on a custom agent's model refusal; the second found a templates size allowance quoting the wrong
  figure, a comment restating the custom effort grammar without citing its rule (R-MNKMN), and the Settings docs page's
  new sentence about deleting sessions not routed to the product part that owns that promise. All were fixed (PR 02 now
  maps the Settings page to that part), and the last review was clean. What they noted only for the record is under
  "Open questions and possible follow-ups".

### Landing

#### What landed with it

This plan was the only one in its round. Since the stack was based, main gained the agent-run-cleanup plan (how the
supervisor finds, restarts and cleans up agents that Farhelm talks to directly rather than through a terminal), fixes to
the agent records tool, instruction changes for plan reviews, and three spec text fixes in the root rules and the file
links part. An independent review read main's changes against this stack. Main changed 39 rules, and this stack cites
none of them, so every citation and comment it rewrites is still true. That includes the two comments in the
supervisor's direct-agent code (PRs 08 and 09), which sit next to code agent-run-cleanup changed but describe parts of
it that did not change. The review also found the stack consistent with main's new instruction that rule IDs serve as
search handles and never as words a reader has to understand. PR 04 removes rule IDs from two `--help` texts, which fits
that instruction.

The rebase conflicted only in bookkeeping files. In the triage outcomes archive, both sides had appended entries, so the
rebase kept both. In TODO.md, PR 10 removes the "Plan decisions to revisit" entry for the answer to this plan's first
block, while main had already removed a neighbouring entry. The resolution drops both and keeps the entry for the second
answer. No PR's own change was altered.

#### Fixes made at landing

None of these changes what the app does, so none needed another spec review.

- The new helm test in PR 06 (an accepted session-list query resets the fields it leaves out) built a one-element array
  by cloning a value. Clippy warns about that, so a clippy run with warnings as errors would fail. The executor ran
  clippy only on the desktop crate. The test now compares against a borrowed slice of the same value, which asserts the
  same thing.
- PR 06's entry in the triage outcomes archive had one line past the formatter's width; it was rewrapped.
- Two doc comments were rewrapped after the spec reviewers noticed them: one in the helm's upload code (PR 06), whose
  rewritten citation ran past the paragraph's width, and, in the supervisor's direct-agent code, the doc comment PR 08
  moved back onto its lookup function, which had a short line in the middle.

#### Review

The spec-compliance review ran in three parts on the rebased stack, and all three found it compliant with nothing to
fix. Every rule change the stack makes is either text you approved at planning (the Skip session confirmations help, the
two rules on which button a deletion question starts on, and the template editor's escaping rule), with the additions
the report lists under "Things you should know", or a module rule widened under your triage decision. One more module
rule edit, which the plan did not list, corrects stale wording: the session list query rule no longer says a command
sets the list's cap, because the cap is fixed. None needs your approval.

The reviewers found PR 10's template editor change consistent with the security rule on text that hosts and agents
supply, R-07RYQ. Stored custom flags that hold hidden characters are now shown escaped. The helm refuses such characters
in a custom agent's model and effort on every save, so the effort box, which does not escape, never has one to show.

#### Things the report should now say differently

Apart from its checks, nothing the report says became untrue. Its skipped list names clippy for the helm and the command
line and the docs website build, which the landing ran; clippy on the helm caught the warning above. The landing also
compared the Settings and template reference screenshots. The checks below are the evidence for the stack as merged.

#### Possible follow-ups

The report's open questions still stand. One more point came up in the review, recorded only, not acted on. Deleting a
leftover container in Settings → Containers starts its question on Cancel, and the comment there says no rule names
that. One reviewer pointed out that the rule that starts a disposable host's deletion question on Cancel (R-4PAGG)
covers deleting a container host, and suggested the comment cite that rule when the leftover being deleted is still a
container host Farhelm knows. The report says these leftovers are never hosts. Which is right depends on whether a
container listed as leftover can still be a known host. Until someone checks, the comment and its copy in the desktop
parity checklist stay as they are. Either way the question still starts on Cancel, so this only affects which rule the
comment cites.

#### Checks

The runtime checks ran on the SSH test worker, an arm64 Linux machine. They ran first at the rebased tip before the
landing fixes (`84502057`), then at the tip with the fixes (`883e2a71`) for the parts the fixes touched. Both are
pre-merge commits. The merged commits differ from the second tip only in `plans/`.

- Desktop app tests for the template editor, Settings and the provider wording module
  (`cargo nextest run -p farhelm-gui --lib -E 'test(/^templates::/) | test(/^settings::/) | test(/^environment_ui/)'`,
  through the recorder): run `d7113071` at the first tip, 646 passed. The landing fixes do not touch the desktop crate.
- The helm's UI channel tests (`cargo nextest run -p farhelm-helm --lib -E 'test(/ui_channel/)'`, through the recorder),
  which include PR 06's new test: run `7cedcfe9` at the first tip and run `2909f687` at the second, 52 passed each.
- Doctests of the crates whose doc comments the stack rewrote
  (`cargo test --doc -p farhelm-gui -p farhelm-helm -p farhelm-proto -p farhelm-common -p farhelm-supervisor`, through
  the recorder): run `63de7e5d` at the first tip, all passed (the crates have no runnable doctests; five in the desktop
  crate are ignored).
- Clippy without `-D warnings`, because main already carries one dead-code warning in the helm (an ntfy settings helper
  only tests have called since #5120) that stops a `-D` run: `cargo clippy --all-targets` and
  `cargo clippy -p farhelm --bins` at the first tip reported that warning and the PR 06 test warning fixed above;
  `cargo clippy -p farhelm-helm -p farhelm-supervisor --all-targets` at the second tip reported only main's warning.

Locally, at the first tip unless noted:

- `python3 -B scripts/spec-for check`: 0 errors and 238 warnings, as on main; again 0 errors at the second tip, with no
  warning naming a file the fixes touched.
- `cargo fmt --all -- --check`: clean at both tips.
- `dprint check` on the changed Markdown, MDX, JSON and TOML files: clean. The triage outcomes archive still fails on
  older entries that were already unformatted on main; the entries this plan appended pass at the second tip.
- `python3 releasing/check-changelog.py format`, `python3 -B scripts/check-test-sleeps.py`, and
  `python3 scripts/check-agents-md.py` (0 errors, 4 warnings, as on main, which has dropped two since the executor's
  run): clean.
- `sh -n scripts/install.sh` and `shellcheck scripts/install.sh scripts/test-install-sh.sh`: clean.
- `python3 -B scripts/test-gui-e2e-smoke.py` (PR 06 rewrote rule citations in the smoke script's docstrings): passed.
- The desktop app's reference screenshots for the Settings and template scenes
  (`python3 scripts/check-gui-goldens.py --scene 'settings-*' --scene 'templates-*'`, through the recorder): no
  differences.
- The docs website build (`bun run build` in `website/`): passed.

Reused from the executor, since the rebase left the code involved unchanged: `bash scripts/test-install-sh.sh` against a
built `farhelm` (run `32ed2917`, 557 checks passed), and its check that `farhelm supervisor --help` and
`farhelm agent rename --help` show no rule IDs.

Skipped: the full workspace test battery and the end-to-end, installer acceptance and provisioning suites, since the
stack's code changes are confined to the template editor, one Settings help string, two `--help` texts, the installer's
closing hint and one helm test. Hosted CI runs only on demand and was not run.
