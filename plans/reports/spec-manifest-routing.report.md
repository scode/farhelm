### What this was about

Spec-compliance reviews were silently missing rules they should have checked. A review sees the rules that
`scripts/spec-for` routes to it, and that routing comes from each module's manifest: the product parts the module can
break and the modules it uses. Two triaged review findings covered the gaps.

The first was about `scripts/spec-for` itself. A directory given as a path failed with a misleading "new file in mixed
directory" error. Citations of the old root specs spelled through their frozen copy (`spec-lore/frozen/SPEC.md`) slipped
past the old-citation check. The list of the GUI's golden screenshots (`crates/gui/farhelm-gui/tests/goldens.txt`) was
marked as bookkeeping, so a change to it routed to no rule, although a component rule names it. Several self-tests were
too weak to catch the bugs they guard against.

The second was that many module manifests left out product parts or dependencies. Changes in those modules (credential
delivery, approvals, direct agents, tunnels, Restart, retired agents and more) never showed the matching rules to a
reviewer. Seven hook-injection rules also sat in the conversation-capture module's spec while their code lives
elsewhere.

You accepted both as triaged and asked for an actual-complexity gate: block if a fix turned out much more complex than
planned. Nothing did, so the gate never fired. At planning you chose to exempt queued review-feedback files from the
stricter old-citation check.

### Things you should know

- spec-for now refuses an existing directory as an input. The error names what does route: the files the change touches
  (existing or planned), `--diff <base>`, or `--part <part>`. A directory is not routed as a set of files: nothing
  promised that, and no instruction file passes one.
- The old-citation check now flags citations spelled through the frozen copy. As you decided, a queued review-feedback
  file is exempt as a whole, while the queue's own instructions stay checked. I also let queued plans, which your
  decision did not name, spell a citation through the frozen copy; that exemption is narrower (see the first open
  question).
- The golden-screenshot list now routes to the GUI crate's product parts and to the component rule that says the list
  verifies the component and dialog screenshots (R-ZXHK1). That second edge needed a dependency the GUI crate's manifest
  was missing: its top-level views do use the components module, so the entry is true.
- #5366 added every manifest entry from the finding that was still open; entries already fixed on main were skipped. One
  entry was a judgment call the plan settled: the supervisor module that samples session activity now implements the
  shell-harness part (it samples shell activity) but not the OpenCode one, since it has no OpenCode-specific logic and
  OpenCode's generic activity status already routes through the agent-integration part.
- The whole-stack spec review added 26 entries beyond the triaged list, all in manifests this stack already touched.
  Each was checked against the module's code before it went in. They are 7 dependencies (one of them the components
  dependency above) and 19 product parts whose promises the module's own code keeps. Some examples: the Tensorlake
  module's SSH settings are why Tensorlake sandboxes sign in with Farhelm's key without prompting; supervisor session
  cleanup keeps terminal tabs running through Restart and moves a checkout to the trash on its last Delete; the GUI's
  popup-menu code closes the session header's menus on Tab and shows trash-cleanup failures in the notification bell. To
  stop each review round turning up a few more, I listed every `spec-for check` warning of the form "this module's code
  cites a rule of a part it does not declare" for the touched modules and settled them all in one pass. The 16 warnings
  left on those modules are citations of a neighbouring module's rule in a test or comment, not promises the module
  keeps.
- The hook-injection rules moved with their IDs, text and test lists unchanged, so none was retired. R-ACMZQ and R-T37C2
  went to the supervisor core module, the other five to the per-harness module, as the plan pinned. One stays imperfect:
  part of what R-KRQ5X describes (appending hooks for older setups and logging when it skips) runs in the supervisor
  core, so a change there still does not reach that rule. Before, the rule reached no reviewer at all.
- Every sensitive path the triage named still fits one reviewer, so no review of it has to be split into shards. The
  agent launch path's must-read grew from 200 to 217 KB, Tensorlake's from 191 to 253 KB, and the GUI popup layers' from
  182 to 248 KB, against a one-reviewer target of 391 KB. The environment, direct-agent, approvals and website paths are
  unchanged because their entries were already on main. The security-model and settings docs pages now map to the
  open-URL-and-tunnels part.
- spec-for check went from 267 warnings on main to 237, with 0 errors.
- Another queued finding, about direct-agent rules whose summaries disagree with their details, also listed some of the
  same manifest gaps in one item. #5366 deleted the manifest finding's file, which that item pointed to, so the item now
  says its manifest half is fixed and archived. Its summary half is still open.
- While this plan ran, main gained the landings of `acp-viewer-step-order` and `queued-prompt-delivery`. The second
  edited three manifests this stack also edits (the direct-agent stream format, the GUI terminal and the GUI focus
  handling), so I rebased the stack onto it before delivering. Each overlap was two independent additions to the same
  list, and I kept both; the triage archive kept both sides' new records too. The figures in this report are from the
  rebased stack.

### Open questions and possible follow-ups

- The queued-plan exemption. Execution found that this plan's own queue file quotes triage text spelled through the
  frozen copy, so the stricter check would have failed on main once the plan landed. I let a queued plan spell a
  citation through the frozen copy. A plain citation of the old root spec in a queued plan still fails, so the check is
  never weaker there than before. The alternative is two allowlist lines for this one file, which the next plan that
  quotes such a triage record would need again. I recommend keeping the general rule. If you prefer the allowlist, it is
  a small follow-up.
- The queued plan `codex-profile-launches` still names the conversation-capture module's spec files as the home of
  R-YD5T9, which now lives in the per-harness module. It also plans to add the Codex harness part to the capture
  module's manifest, which #5366 already did. Routing by rule ID still finds the rule, so I recommend letting its
  executor adjust; no plan edit is needed.
- Reviewers suggested three new `spec-for check` warnings, each of which would have caught a kind of gap fixed by hand
  here:
  - a rule count quoted in a size allowance that disagrees with the file (the supervisor core's internals said 58 and 75
    rules where the file held 57);
  - a path that a rule names whose own routing does not reach the rule (the golden-screenshot case);
  - a module whose code uses another module it does not declare as a dependency.

  I recommend the second and third as one TODO, since they find routing gaps automatically; the first is cosmetic.
- Modules this stack did not touch still carry warnings that their code cites a rule of a part they do not declare. I
  recommend no blanket sweep: many are tests citing a neighbouring part, and each needs its own judgment, which the next
  plan touching that module's manifest can give.
- A frozen-copy citation written as an absolute path or a URL is still not flagged. There are no instances today; no
  follow-up recommended.
- The containerized-sessions docs page describes tunnels, but the website manifest does not map it to the
  open-URL-and-tunnels part. Routing still reaches it through the container part, so nothing is missed today; no
  follow-up recommended.
- R-KRQ5X's leftover gap (above): the options are splitting the rule so the core half lives in the core module, or
  leaving it. I recommend leaving it unless that core code changes.

### PRs

- #5365: spec-for refuses directory inputs, flags frozen-copy citations of the old root specs, and routes the
  golden-screenshot list; its self-tests now cover these, the split and root budgets, and ID minting.
- #5366: adds the parts and dependencies the module manifests missed and moves the hook-injection rules next to their
  code.

### Checks

Run now, at the stack's head:

- `python3 -B scripts/test-spec-for.py`: 182 tests pass.
- `python3 -B scripts/spec-for check`: 0 errors, 237 warnings (267 on main). On #5365 alone, the old and new spec-for
  gave the same warnings, so the tool changes added none of their own.
- `python3 -B scripts/spec-for --root <tree> --json <path>` for each sensitive path, on the base tree and at head: the
  sizes reported above.
- `dprint check` on the changed files, except `TRIAGE_OUTCOMES_ARCHIVE.md`, which is deliberately not reformatted (main
  already fails dprint there, and formatting it would rewrap frozen records).
- `python3 scripts/check-agents-md.py`: 0 errors.

Reused: a mutation run of #5365's six fixes, each with its guard removed (13 mutations, all caught by the self-tests).
It ran on the same script and tests #5365 has now; the later amends to #5365 changed only a manifest, and the rebase
only the triage archive.

Skipped: Rust, JavaScript, desktop, installer and provisioning tests, and so no recorder runs. Both PRs change only the
spec tooling, its self-test and spec files, and no product code.

### Review gate

Each PR got one fresh-context Opus 5.5 review at high effort. #5365's found one medium problem: formatting the triage
archive had rewrapped 24 frozen records. I fixed it by restoring the archive and appending the entry by hand. Its lows
(an unanchored exemption pattern, a fixture shaped like a golden list) and nits were fixed too, except two I left on
purpose: the absolute-path case above, and a nit that the directory error prints the module listing (the tool's other
errors do the same). #5366's review found nothing above low; its stale pointer and commit-title nit were fixed, and the
R-KRQ5X placement is above. Both reviews ran before the whole-stack review's additions, which only the spec-compliance
reviews checked.

The spec-compliance reviews of #5365 (one reviewer) and #5366 (three shards) were clean before their first pushes, with
record-only findings. The whole-stack review took six rounds of three reviewers each. Rounds one to four each found gaps
in manifests this stack touches, which went into the PR they belong to. Round five was clean in all three shards, and so
was round six, run on the rebased stack, which also judged the rebase's merges correct. Their record-only notes are the
leads above and the queued-plan exemption, which is the first open question. No finding needed a block.

### Landing

#### What landed with it

This plan was the only one in its round, and main had gained nothing but queue bookkeeping since the stack was built, so
there was nothing for it to interact with and no separate cross-plan review was needed. The stack rebased without
conflicts.

#### Fixes made at landing

One. The plan appends its triage outcome to `TRIAGE_OUTCOMES_ARCHIVE.md` by hand, because formatting that file would
rewrap older records (the report explains this). The hand-written entry's Execution line was wrapped short, which the
Markdown formatter flags. I joined the line in #5365, which changed nothing else. The archive's older records are
untouched.

#### Review

Three spec-compliance reviewers split the rules between them. All three found everything compliant, and nothing needed
you:

- Every manifest entry the plan added is true of its module's code: each new "implements a part" or "depends on a
  module" claim was checked against imports, re-exports or the rule IDs the code cites.
- The seven rules about how Farhelm injects its hooks into an agent's launch moved from the conversation-capture
  module's internals to the per-harness module (five) and the supervisor's core (two), unchanged word for word. That is
  where their code lives, so a future change to that code now reaches them, apart from the part of R-KRQ5X that runs in
  the supervisor's core (the report's open question). One of them governs a trust bypass, but its meaning did not
  change, so it needed no approval.
- The agent-credentials shared contract now names host launching among the code that handles credentials. That code
  already followed the contract's rules: it reads the shared credential files and passes their contents only to the
  agent's environment, never on a command line or in a launch record.
- spec-for's new refusal of directory inputs does not apply to `--diff`, so the reviews of every later change still see
  every path it touches.

#### Possible follow-ups

The report's open questions stand, especially the queued-plan exemption. The reviewers add these, none of which blocks
anything:

- The exemption itself: spec-for now lets a queued plan cite the old root specs by their frozen path
  (`spec-lore/frozen/...`) without a finding. Your earlier decision covered queued review-feedback files only. The check
  is still stricter than before the plan, which skipped every such path, and a test pins exactly what is allowed.
- Sixteen warnings remain where a touched module's code or tests cite a part its manifest does not list (the desktop
  GUI's focus, store, popup-layer and terminal modules, the GUI's top level, and the protocol's direct-agent module).
  The plan judged each to be a citation of a neighbouring module's rule in a test or comment, not a promise the module
  keeps, and left them; the lead reviewer notes that some could still be missing manifest entries. A check that turned
  each such citation into a one-time "does this module implement the part?" decision would clear them.
- The check for citations of the old root specs still misses an absolute path or a GitHub link to the frozen copy. That
  was already true before the plan, and there are no such citations today, so the report recommends no follow-up. A
  self-test case and a matching fix would close it.
- The rule for the setting that turns hook injection off (R-QGPGP, now in the per-harness module) says the setting is
  read once when the supervisor starts. That read happens in the `farhelm` binary's startup code, so a change there does
  not reach the rule. That gap predates the plan.
- The per-harness module's internals introduction could now also name the supervisor's core as code its rules govern.

#### Checks

Everything below ran locally. The plan changes no product code: only the spec-routing tool (`scripts/spec-for`) and its
self-test, module manifests, three supervisor internals files moving rules between modules, and queue bookkeeping. The
checks first ran at the rebased tip (`16cf3bff`), then the ones the landing fix could affect ran again at the fixed tip
(`e3432c44`). The merged heads differ from that tip only in queue bookkeeping under `plans/`, which no check reads: main
and the tested tree have no difference outside `plans/`.

- `python3 -B scripts/spec-for check`: 0 errors at both tips, with 237 warnings, down from 267 on main before the plan;
- the tool's self-test (`python3 -B scripts/test-spec-for.py`): 182 tests passed;
- `python3 releasing/check-changelog.py format` and `python3 scripts/check-agents-md.py`: passed, and the instructions
  check reported only the warnings main already has;
- `dprint check`: at the first tip it failed on one line of the plan's own appended entry in
  `TRIAGE_OUTCOMES_ARCHIVE.md` (see "Fixes made at landing"). At the fixed tip it passed on every changed file except
  that archive, where it now fails only on older records that are already unformatted on main; the plan only appends to
  it, and its appended entries are formatted.

Skipped: every Rust, JavaScript, desktop, installer and provisioning test, and the real-agent tests. No code they
exercise changed, and the spec tool's own behavior is covered by its self-test. Hosted CI runs only on demand.
