### What this was about

Seven review findings about how the session launcher marks experimental agents, and about the launcher's model list and
search results. The maintainer triaged each on 2026-12-12 and settled the open design choices when the plan was made on
2026-12-13. One draft PR per finding:

- **Where the Experimental badge appears.** The rule for experimental agents said the amber badge appears "wherever the
  harness appears", but the app deliberately leaves it off labels shown after the agent is chosen. It also justified
  that by saying the chip and the warning callout are always on screen beside the footer, which a tall form scrolls
  away. The rule now scopes the badge to the places where the agent is chosen (and the held agent in Restart with),
  using the maintainer's approved wording (#5484).
- **The badge's color on selected rows.** On a selected chip or a highlighted row the badge is drawn white on the accent
  color, because amber cannot be read there. The rules said amber everywhere. Both rules now record the exception, in
  the approved wording (#5485).
- **Long experimental names in a narrow window.** In the launcher's narrow search popover, two long experimental
  template names or model IDs that differed only at the end were cut off at the same point and looked identical, and a
  long model ID could lose its "(Antigravity (ACP), past launch)" suffix. Those rows now wrap the whole name and put the
  badge below it (#5491).
- **Right-to-left text in recent setups.** Recent-setup summaries (and the saved Cursor line in Clone and Replace with)
  joined saved values such as a model ID, a custom agent name, custom flags or a wrapper and the app's own labels into a
  single run of text, so a right-to-left value could visually reorder the labels around it. Each saved value is now kept
  apart from the labels. The session list, which builds its agent line the same way, was fixed too, as the maintainer
  chose (#5503).
- **The model list's highlight jumping rows.** If the user arrowed to "Show every harness's models" before the models
  finished loading, the highlight stayed on the same row number when they arrived, so Enter picked whatever model now
  sat there (and could switch agents). The highlight now stays on the row the user moved to (#5504).
- **Model rows and screen readers.** The rule said arrow keys reach the model rows through the input's "active
  descendant", wording left over from the old web launcher; the current toolkit cannot wire that across the separate
  popover layer. What that leaves: while focus stays in the model field, the app does not tell a screen reader which row
  the arrow keys moved to; each row still exposes its name (including "Experimental") and whether it is selected. This
  comes from reading the code, not from a screen-reader session. As the maintainer chose, the rule now describes the
  rows as built and records this as an accepted gap rather than patching the vendored toolkit (#5516).
- **Search results keyed by position.** Each search result's identity was its position in the list. When a live update
  removed a result and slid another into its place, the newcomer inherited the old row's hover state: an experimental
  template's warning tooltip could stay over the ordinary template that replaced it, and a click whose row was replaced
  between press and release applied the replacement. Results are now keyed by what they offer (#5517).

### Things you should know

- **Approved wording replaced a newer summary.** After the plan was written, another change (#5463) shortened the
  experimental-agent rule's one-line summary. The approved wording was applied verbatim anyway, since it was approved
  word for word, so #5463's shorter version of that line is gone. The line is longer than #5463 aimed for (about 600
  characters against roughly 400) but within the spec file's size limit. The rule's change history notes this.
- **The start column's marked row.** In the wide launcher, the start column draws the template or recent setup that last
  filled the form on the accent color without it being "highlighted", so its badge is also white-on-accent. The approved
  wording names "selected chips or highlighted rows"; rather than reword your approved text, one sentence in the
  launcher spec's detail for the badge says the marked row's badge is inverse too.
- **Only the narrow search popover wraps long names.** The finding was about the narrow results. The model list's own
  dropdown and the start column's template list still cut long names at the end, and the wide search pane's middle
  truncation can still hide the end of a very long ID; they were left as they were (see follow-ups).
- **Search highlighting in recent setups.** Because each saved value is now kept apart from its label, a search-term
  underline can no longer run across a label and its value ("Model: gpt"); matching itself is unchanged.
- **A highlighted model that disappears.** If the highlighted model row leaves the list before Enter (the agent changed
  under the open list, say), Enter now chooses nothing, drops the highlight and shows "That choice is no longer
  available; choose a current result" under the model field, the same message the search field uses. The launcher spec
  gained a rule that the highlight follows its row (R-0S9JG). The message sits under the field while the model list is
  still open, where the field's two older refusal messages also appear; whether the open list covers it was not checked
  in a running launcher.
- **A press whose result vanishes mid-click does nothing.** As you chose, a click whose search result or start-column
  template is removed and redrawn between press and release is dropped silently, with no message; a click on a result
  that was withdrawn but not yet redrawn still gets the "no longer available" message. The launcher spec now says so,
  and the rule's change history records your decision.
- **Saved folders listed once.** Search rows must each have a unique identity now, so two saved folders that display the
  same path (a symlink, or a home directory that moved) appear as one row. Nothing becomes unreachable: picking either
  row always filled in the same displayed path, so the two rows were the same choice.
- **Documentation screenshots.** The scripts that capture the docs screenshots for "Start a session" and "Launch
  templates" were updated to find rows by their new identities, which include the agents' internal names. They could not
  be run here (the capture needs a desktop compositor this machine does not have), so the next docs-screenshot refresh
  is their first real run.
- **Bookkeeping.** The launcher's model, search and recent-setup code now lists the product rules and other parts it
  relies on, so a later change to those rules triggers review of this code.
- **The plan named the wrong file for one rule edit.** The model-list accessibility rule had moved to the model list's
  own spec file before this plan ran; the approved text went there.
- **Changelog.** The narrow-window fix extends the unreleased Antigravity entry instead of adding its own, since the
  badge has not shipped yet. The recent-setup entry leaves out the saved Cursor line for the same reason.

### Open questions and possible follow-ups

- **Recent setups in the start column are still keyed by position** (this predates the plan and was outside its scope).
  If the launch history re-reads and reorders them between a press and its release, the release applies a different
  recent setup than the one pressed, and a hover tooltip can carry over the way search results' did. The launcher spec's
  silent-drop sentence therefore covers search results and start-column templates, not recent setups. Recommendation: a
  follow-up to key them the way search results now are; it is a misfire, though a narrow-timing one.
- **Summary length.** If you prefer #5463's shorter summary for the experimental-agent rule, a follow-up can shorten the
  approved text; that rewording needs your approval. Recommendation: leave it.
- **Badge wording.** Your approved wording could say "on the accent selection fill" instead of "selected chips or
  highlighted rows", which would cover the start column's marked row without the extra sentence. Recommendation: leave
  it; the extra sentence is accurate and costs nothing, and rewording needs your approval again.
- **The model-field message under an open list.** Recommendation: look at it on the next devbuild of the launcher; if
  the open list hides it, one follow-up covers all three of the model field's messages.
- **Docs screenshots.** Recommendation: expect to adjust the two updated capture scripts on the next screenshot refresh,
  or run them once on a machine with a desktop compositor before then.
- **Truncation elsewhere.** The model dropdown and the start column's template list could get the same wrapping, or
  hover help naming the full ID. Recommendation: only if long experimental names are seen colliding there.
- **Badge color tests.** The tests for the launcher's badge rule do not check colors, so a regression to amber on the
  accent fill would not be caught by them (the GUI screenshots would). Recommendation: low priority.
- **Wording.** The launcher spec's vanished-choice rule says "the field" shows the message; it means the search field,
  now that the model field shows it too. Recommendation: tidy up with the next edit to that rule.

### The PRs

- #5484 — docs(spec): scope the experimental badge to where the agent is chosen
- #5485 — docs(spec): record the inverse experimental badge on selected rows
- #5491 — fix: keep long experimental names whole in narrow launcher results
- #5503 — fix: isolate each saved value in recent setup summaries
- #5504 — fix: keep the model list highlight on its row as models load
- #5516 — docs(spec): describe the model rows' accessibility as built
- #5517 — fix: key launcher search results by their choice, not their slot

### Checks

Run on the stack's final revision (#5517 at d4dd7ec8):

- `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --check`, `python3 -B scripts/spec-for check`
  (0 errors), `python -B scripts/check-test-sleeps.py` (0 unannotated), `python3 releasing/check-changelog.py format`
  and `python3 scripts/check-agents-md.py` (0 errors), all passing.
- GUI screenshots: `python3 scripts/check-gui-goldens.py --scene 'launcher*'` (run 83b6c489) and `--scene 'session*'`
  (run 99667b1d), passing.

Reused:

- `cargo nextest run -p farhelm-gui --lib -E 'test(/^launcher::|^templates::|^session_list::/)'`: 1662 passed (run
  a69e761c-01c8-49eb-9992-5bee523056b5) at the stack tip f99f26ab. Since then only spec files, module manifests, code
  comments and one test's description changed, so no compiled behavior or test differs. This run covers every PR's final
  code together.
- Per PR, while each was being built, the new tests and the affected launcher sets, all passing: #5491 (runs 8d10a0ca,
  053852fc), #5503 (09d687cd, 01f88e28), #5504 (0ee6acb1, ccdc345f), #5517 (692868f0, ff4b0c54). Some review fixes came
  after these; the stack-wide run above covers them.
- Negative controls, each new test failing as intended against the old code: #5491 (1c15acf5), #5504 (6756ba04), #5517
  (294a82b6).

Skipped:

- The docs screenshot capture: it needs a desktop compositor not available here (see above).
- Other crates' tests and the end-to-end suites: the change is confined to the desktop app's launcher and session-list
  views, with no helm, supervisor, wire or storage change.

### Review gate

- Every PR passed its independent code review (one fresh reviewer per PR); every finding was fixed or is a decision
  noted above.
- Spec compliance: the three spec PRs (#5484, #5485, #5516) and #5504 had their own spec reviews. #5504 was reviewed,
  then re-checked three times while its rule text and error message were revised.
- The whole stack had a final spec review (two reviewers, each taking half of the rules). They asked only for
  bookkeeping and wording fixes, none needing you: a sentence in the launcher spec about clicks whose result vanishes,
  corrections to which rules and parts three areas of launcher code declare they rely on, and two outdated rule
  references in code comments. A follow-up review of those fixes caught one overclaim (the recent-setups item under
  follow-ups) and asked for a recorded note of your silent-drop decision; both were done and reviewed again. That
  review's one remaining point, making the rule's summary say "removed and redrawn" as its detail already did, was fixed
  afterwards and checked against the reviewed detail rather than by another review.
- The two rule edits that needed your approval, the badge's scope (#5484) and its color on selected rows (#5485), match
  your approved text word for word. The other spec changes record decisions you had already made or behavior as built
  (the model-row accessibility gap you chose in triage, the start column's marked row, the highlight following its row,
  the silent mid-click drop), so they needed no new approval.

### Landing

#### What landed with it

This round landed only this plan. Since its stack was based, main gained three plans:

- `host-provisioning-and-creds-ui`: automatic host updates, the environment launch size check and SSH host credentials;
- `retired-cursor-polish`: finishing the retirement of the Cursor agent, including refusing a template's initial prompt
  while a retired agent is selected, and scoping the clearing of permission settings on an agent switch to the launcher;
- `spec-for-check-routing-warnings`: two new spec-tree warnings, one for a rule that names a file it does not route to,
  and one for code that uses a module its spec manifest does not declare.

Main also gained a test-only change that keeps test helms offline (#5511), a rule-summary wording fix for host operation
waits (#5512) and changes to the review instructions (#5513).

The rebase conflicted only in shared bookkeeping files: the triage outcomes, their archive, the review queue's index and
the spec history. Where both sides had removed different entries, the resolution keeps only what both sides kept, so no
entry either side removed came back. The stack's own changes came through identical to what the executor delivered.
Neither side bumped the database schema or the wire protocol.

The Cursor plan and this one both change launcher templates and the agent-option rules, and both edit the session list.
An independent cross-plan review read the two against each other: refusing a template prompt for a retired agent, the
retired agent's read-only Custom words next to this plan's summary changes, the session list's agent line and the new
search-result identities. It found no interaction. The new manifest warning from main fires on modules this plan
touched; the dependencies this plan and the landing declared clear those warnings (see below).

#### Fixes made at landing

The spec-compliance review of the rebased stack asked for two fixes, both made in the stack before it merged:

- **Undeclared dependencies.** The session list, the launcher's search and its recent setups use other parts of the
  desktop (the helm client, the recent setups, the model list, the launch code and the settings) without declaring them
  in their spec manifests. Most of these uses predate the plan, but the plan edited those modules and their manifests,
  so the landing declared them (in #5517). A later change to those parts' rules now triggers review of this code.
- **A review-queue item this plan resolved.** A queued trailing-review item listed four rules a much older change had
  dropped from the experimental-agent and slash-menu summaries. One of them, that the experimental-agent rule's summary
  no longer named where an open session is marked, is fixed by the approved summary this plan applied. The landing
  removed that sub-item and left the other three (in #5484).

Because the first fix routes the review to rules the first review had not covered, a fresh delta review ran over the
fixes.

That delta review came back clean. Each new declaration matches a use the code already makes, none of the newly covered
rules is broken by the stack, and the three sub-items left in the queue item are still open on main.

#### Review

The landing ran the spec-compliance review on the rebased stack in two parts. One came back clean; the other, which also
looked for what the routing missed, asked for the two fixes above, which a delta review then verified. The cross-plan
review found no interaction.

Record-only findings not already in the report:

- **A rule naming vendored code.** The model-list accessibility rule names the vendored toolkit file whose limitation it
  records as an accepted gap. The new spec-tree check warns that the file does not route to that rule. The citation is
  accurate, so it stays as a warning.
- **Two older places where code and rules disagree**, which this plan does not depend on. Two launcher labels put the
  app's own words inside one host-supplied value ("new" before a name, and a host name with its phase words), where the
  rules keep such values apart (R-N9C6S). The model list's row identities do not separate their parts unambiguously, so
  a model ID ending in a word the row uses for its other parts could collide with another row's identity (R-VZ0AB).

#### Things the report should now say differently

- **Bookkeeping.** Besides the launcher's model, search and recent-setup code, the session list now also declares the
  parts it relies on, and the declarations go further than the report says (see "Fixes made at landing").

#### Checks

The checks ran on the rebased stack before the landing's two fixes. Those fixes changed only spec manifests and a
review-queue item, which no build or test reads, so the runs below cover the merged code.

Clippy and the desktop's tests ran on the SSH test worker (arm64 Linux). Each test run went through the test recorder
with the pinned nextest, and the run IDs are the recorder's:

- `cargo clippy --workspace --all-targets` and `cargo clippy -p farhelm --bins` (the shipped binary's feature set), both
  without `-D warnings`: only the warning main already has (the helm's unused notification-settings save);
- the desktop's library tests, `cargo nextest run -p farhelm-gui --lib`, which hold every launcher, template and
  session-list test the plan touched: run `6856da90`, 4062 passed (4 skipped).

Locally:

- the GPUI golden screenshots for the launcher scenes, `scripts/check-gui-goldens.py --scene 'launcher*'`: run
  `166c376f`, passed;
- the GPUI golden screenshots for the session scenes, `scripts/check-gui-goldens.py --scene 'session*'`: run `c94803a3`,
  passed;
- `python3 -B scripts/spec-for check`: 0 errors at every PR of the final stack;
- `python3 -B scripts/test-spec-for.py`: 222 tests passed;
- `python3 scripts/check-agents-md.py`: 0 errors;
- `cargo fmt --all -- --check`: clean;
- `dprint check` on the changed Markdown files: clean. The triage archive was left out: main's copy already has older
  entries dprint would rewrap, and those records are frozen;
- `python3 releasing/check-changelog.py format`: clean;
- `python3 -B scripts/check-test-sleeps.py`: no unexplained test delays.

Skipped: the helm, protocol, host and end-to-end suites, and the full workspace battery. All of the plan's code changes
are in the desktop app; besides those it changes specs, changelog fragments, review-queue records and two
docs-screenshot capture scripts. The docs-screenshot capture needs a desktop compositor this machine does not have (the
report already says so). Hosted CI runs only on demand and was not run.
