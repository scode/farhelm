### What this was about

Four problems the trailing review found with `/clear` on a directly integrated agent (today only Antigravity, over ACP).
Each one shows up when a clear meets a lost connection or a Restart. You decided in triage to act on all four. Each
outcome is its own PR:

- **The old conversation came back after a reconnect** (outcome `trailing-clear-reconnect-reverts`, #5450). The desktop
  showed the fresh conversation a clear opened, but the supervisor had not saved it yet. If the connection to the agent
  then dropped, and enough output followed to push the agent's answer out of the agent's own buffer, the reconnect
  replayed the clear as if it never finished. Farhelm then went back to the old conversation, and later prompts and
  Restart used it. Now the fresh conversation is shown only after the supervisor has saved it, so a reconnect cannot
  roll it back.
- **Restart racing a clear** (outcome `trailing-clear-during-restart`, #5451, spec only). If a clear finishes after
  Restart has already chosen which conversation to continue, Restart carries on with the earlier conversation and its
  transcript. You approved keeping that cutoff and writing it down. The spec now says so. It also says that a change
  already visible when Restart chooses still makes Restart refuse, as before.
- **A prompt waiting behind a clear was lost on Restart** (outcome `trailing-clear-restart-held-prompts`, #5456). After
  `/clear`, prompts you send while the agent is setting up the new conversation are held, and the desktop shows them as
  queued. The agent reads as Idle during that setup, so Restart went ahead without asking. It carried only the
  transcript, which does not hold those prompts, so they were gone. Now both Restart and the "Restart with" action
  refuse while a clear holds prompts and the agent is running. The message says prompts are waiting, to try again once
  they have been sent, or to stop the agent to give them up. Retrying once they have gone out works.
- **A lost prompt's warning vanished when a clear finished during recovery** (outcome
  `trailing-clear-replay-lost-prompt`, #5464). When the supervisor recovers a connection and finds that a queued prompt
  may never have reached the agent, it warns about each such prompt. If a clear's fresh conversation then opened, the
  transcript reset kept only the warning about discarded prompts and dropped the per-prompt warnings. Now every warning
  from that recovery is shown again at the start of the fresh conversation.

### Things you should know

- **The first fix adds a short wait after a clear.** Between a clear finishing and the supervisor saving it (normally
  well under a second), the supervisor turns away a viewer attaching to the session as temporarily unavailable ("not
  saved yet; attach again shortly"). The desktop treats that like a host that is still being picked up and attaches
  again on its own, so a user should see at most a brief delay, not an error. In the same window, a plain Restart
  refuses with a message that the agent has moved to a conversation Farhelm has not recorded yet, and to try again
  shortly. If the agent's host ends inside that window, the clear ends with it. Restart then continues the conversation
  Farhelm last recorded, the one from before the clear.
- **Prompts held for other reasons are still lost on Restart.** The new refusal covers only prompts a clear holds.
  Prompts waiting behind a permission request or a cancel are left out on purpose. In those cases the agent reads as
  Waiting or working, so Restart already asks before stopping it, and agreeing gives those prompts up, as before. Once
  the agent has ended, a clear's held prompts were already dropped with a warning each, so the refusal applies only
  while the agent runs.
- **The restored warnings are only as durable as any notice.** If the connection is lost again, or the supervisor
  restarts, before the supervisor saves a checkpoint holding the restored warnings, they can still be lost. That was
  already true before this plan and is not made worse. The spec now says so.
- **One spec addition went beyond the plan's list** (DECISION). The plan named two rule edits for the fourth fix. The
  rule on warning about lost input (R-650Q4) also gained a sentence saying the warnings carry into a clear's fresh
  conversation, and the durability caveat above. Readers of that rule need to know where the warnings go. The spec
  review judged it consistent with settled intent.
- **One rule moved unchanged** so the product spec could rely on it: the final check that refuses a relaunch when a
  conversation report races Restart (R-8G7M0). In #5451 it moved from the supervisor core's internal notes to the core's
  contract. The product rule on the Restart cutoff leans on it, and the spec tooling only sends reviewers of that rule
  to contracts, never to another module's internal notes. Its text did not change.
- **Changelog.** The plan says no release note is needed. That answer covers the curated release entry; the repository's
  rules still ask every fix PR to add changelog wording. A fix to work not yet released amends that work's existing
  entry instead of adding a new one. So all of it goes into the existing unreleased fragment for Antigravity over ACP
  (`antigravity-acp.md`), as paragraphs that amend the `agent-run-cleanup` plan's text there. That plan's "not fixed
  here" note about lost held prompts was removed, since #5456 fixes it.
- **Main moved under this stack, and the stack was not rebased.** Executors never rebase onto main, and you repeated
  that instruction during this run. The landing rebase has three overlaps to work through:
  - The spec-module split (#5461) broke the supervisor core's internal notes into smaller files. The relaunch check
    above now sits on main in the internal notes for report admission, the part of the supervisor that accepts an
    agent's conversation reports, while #5451 moves it into the core's contract. The landing should keep it in a
    contract, for the reason above, not back in internal notes.
  - The spec-summary tightening (#5463) rewrote summary lines in rules this stack also edits, so the stack's added
    summary sentences may need refitting to the tighter style.
  - The `permission-request-integrity` plan landed on main after this stack's base, with large changes to the same ACP
    driver, its tests and the direct-agent contract. I saw no design overlap, but those files will conflict as text.

### Open questions and possible follow-ups

- **The queued plan `acp-supervisor-prompt-queue` needs a revision before it runs.** Its goal file tells its executor to
  remove the field that kept only the discard warning. After #5464 that field holds every recovery warning. Followed as
  written, that plan would undo the fourth fix.
- Prompts held behind a permission request or a cancel are still lost when you Restart a Waiting or working agent and
  agree to stop it (above). Whether Restart should refuse or carry them over too is a scope decision for a follow-up.
- The docs page on stopping, restarting and resuming could mention the new "prompts are waiting" refusal.
- Record only, declined: two minor spec wordings. The product rule on the Restart cutoff (R-BPTZ2) lists the checks that
  still run after Restart decides, and that list does not name the new refusal for held prompts at the moment the old
  agent stops. The list reads as examples, so it is not untrue. The moved relaunch check sits in the contract's group
  for "Restart with" although it covers plain Restart too.
- Record only, declined: reviewers suggested two more supervisor-level tests, one pinning the Restart cutoff of #5451
  and one showing that a Restart goes ahead when a clear holds prompts but the agent's host is gone. Both behaviors are
  already pinned by tests one layer down, in the agent runtime.
- Record only, left out: a reviewer suggested declaring that the supervisor's direct-agent code implements the agent
  CLI's core rules (the `farhelm agent` commands). A later reviewer argued that would be untrue, because that code
  decides neither which conversation an agent restart targets nor whether it may stop a working agent. I left the
  declaration out.

### PRs

Outcome-to-PR mapping, one PR each, stacked in this order:

- [#5450](https://github.com/scode/farhelm/pull/5450/changes) fix: keep a cleared conversation through a reconnect
  (`trailing-clear-reconnect-reverts`)
- [#5451](https://github.com/scode/farhelm/pull/5451/changes) docs: say which conversation a restart racing a clear
  resumes (`trailing-clear-during-restart`)
- [#5456](https://github.com/scode/farhelm/pull/5456/changes) fix: refuse a restart while a clear holds prompts
  (`trailing-clear-restart-held-prompts`)
- [#5464](https://github.com/scode/farhelm/pull/5464/changes) fix: keep lost-prompt warnings when a replayed clear opens
  (`trailing-clear-replay-lost-prompt`)

### Checks

Every runtime check went through the test recorder with 4 nextest slots and no retries.

Run now:

- `cargo nextest run -p farhelm-supervisor --lib -E 'test(/^direct_agent::/) | test(/service::core::tests::direct_agents::/)'`.
  This selection passed at each fix's own revision. For #5450, run `3decc315-a132-4436-873d-b724f5642119` passed 195,
  then `b8db91e8-c9ef-4558-bf59-de72c92096ed` passed 196 after review fixes. For #5456, run
  `4a5cbcbb-9308-4dea-96dd-871f1fcd9e7a` passed 200 before review fixes, and `d49fc17d-3395-483a-98c6-ab20bae537a4`
  passed 200 after them. The count stays the same because the review's retry-after-delivery check was added to an
  existing test, not as a new one. Its later edits were to comments and spec text only. For #5464 before review fixes,
  run `1d8388f6-1403-4345-86c9-445eb39a6e35` passed 201. At #5464 after its review fixes, run
  `e41b42a4-ed61-4686-ae7d-770f4d15c9f9` passed 201.
- `cargo nextest run -p farhelm --test e2e -E 'test(direct_agents::)'`: 21 passed at #5450
  (`50e72617-5168-47b1-af03-23725d964680`) and at #5456 (`cf44e745-1b22-4f2f-b7dd-5346b615e711`). One test in the
  selection printed a SKIPPED message: it skips its zsh step because zsh is not installed on the test machine. That step
  checks the agent command's login-shell setup, which this stack does not touch.
- The new replay tests of #5464 together with their neighbors, 4 tests, passed (run
  `23b52c94-0917-4c3a-8230-c30ef6868c89`). A mutation check then ran the new test alone with the fix partly undone (the
  per-prompt warnings left out of the fresh conversation). It failed as intended (run
  `d6fa37d1-ee40-401c-874d-1dc9260984e1`), and the fix was restored before the later runs.
- `cargo clippy` with warnings denied, `cargo fmt --check`, the test-sleep check (0 sleeps without a rationale) and
  `python3 releasing/check-changelog.py format`, at each fix PR's final code revision.
- `dprint check` on the touched spec files and `python3 -B scripts/spec-for check`, at the final stack tip. The spec
  check reports 5 errors. They are in the `permission-request-integrity` plan's own files, which cite rules that its
  stack adds. That stack had not landed at this stack's base, so the rules are missing there. It has landed since, so
  the errors should be gone once this stack is rebased onto current main. None of them comes from this stack.

Reused:

- For the final stack tip, the library selection of run `e41b42a4-ed61-4686-ae7d-770f4d15c9f9`. The tip differs from
  that run's revision only by the two spec summary lines the whole-stack review corrected.
- For #5464 and the final tip, the end-to-end direct-agent selection of run `cf44e745-1b22-4f2f-b7dd-5346b615e711`, at
  #5456. #5464 changes only how the supervisor keeps recovery warnings inside one runtime, which the library selection
  covers.

Skipped: runtime tests for #5451, which changes only the spec (per the plan). Desktop, helm, installer and provisioning
tests were also skipped: nothing in the stack touches them.

### Review gate

Every PR had an independent Opus 5.5 high-effort code review, and every PR with a spec edit had the spec-compliance
review before its first push. No PR's code review was repeated after its fixes. Where a fix changed a refusal or a
rule's coverage, the spec review was run again instead, as noted below.

- **#5450: code review corrected locally.** It found one medium and three low issues, plus two nits, all fixed in the
  PR. The medium one: if the agent's host ended before the save, the gate on showing the fresh conversation could stay
  shut. **Spec reviews: reviewed clean at the final revision, after two rounds corrected locally.** The first two rounds
  found a missing declaration in the module's spec routing and an incomplete rule detail for a host ending mid-save. The
  third round, on the corrected PR, was clean.
- **#5451: code review corrected locally.** It found two medium issues, three low issues and a nit, all in the new spec
  wording, and all fixed. The cutoff applies only to a Restart that names no target conversation. It also covers the
  wait for earlier launches to settle, during which viewers are still attached. And a host that has gone carries no
  transcript. **Spec reviews: reviewed clean at the final revision, after two rounds corrected locally.** Those rounds
  corrected rule details and added the spec history entries recording your approval. The third round also covered the
  rule move added to this PR.
- **#5456: code review corrected locally.** One finding was a doc comment wrongly claiming that stop consent protects
  prompts held behind a permission request. The others were the changelog paragraph sitting in the wrong place, two
  tests whose "still attached" checks could not fail, a missing test that a retry after delivery succeeds, and a rule
  move that belonged in #5451. **Spec review corrected locally, not repeated.** One shard found a wrong rule citation
  and wrong history dates, both fixed. The other shard was clean.
- **#5464: code review corrected locally.** No high or medium issues. Its low findings were an overclaim about a second
  reconnect and an untested case where the agent's answer arrives live. **Spec review: reviewed clean.**
- **The whole stack: corrected locally, not repeated.** It was reviewed in two shards from the stack's base to its tip.
  One shard found that the two summary lines #5456 adds say Restart refuses whenever a clear holds prompts. Their detail
  text and the code refuse only while the agent runs. Both summaries now say "and the agent runs", in #5456 itself, with
  #5464 rebased on top. The fix changes no behavior, routing or test, so no repeat review ran. The other shard, which
  also checked the change as a whole, was clean with notes for the record only (listed under follow-ups above). Neither
  shard found anything that needs your decision.

### Landing

#### What landed with it

This plan was the only one in its round. Since its stack was based, main gained these code changes:

- the plan permission-request-integrity (#5354 to #5426), which changed how direct-agent sessions keep, show and answer
  permission requests, gave each tool call its own identity and added a third checkpoint format;
- the plan notifications-and-activity-status (#5427 to #5442), about when a session counts as seen and alert timing;
- spec tooling and spec-tree changes (#5454 to #5463), which split several large spec modules into smaller ones and
  tightened rule summaries, with no code changes.

Main also gained documentation and TODO.md changes and plan bookkeeping.

The permission-request work changed the same direct-agent driver and runtime files as this plan. An independent review
read the two against each other and found no interaction. The state this plan adds (whether a cleared conversation is
saved yet, and which recovery warnings to repeat) lives only in memory and never enters a checkpoint, so the new
checkpoint format is untouched. A clear is refused while a permission request is pending, and requests that arrive
during a clear are cancelled, so the kept-request work never meets a clear in flight. Main's change that sends a
permission request to viewers whole is held back like any other event while the cleared conversation is unsaved. Main
added a database schema step in the helm; this plan adds none, and neither side bumps the protocol version.

The rebase left each PR's code unchanged. Its conflicts were all in text:

- the triage records and the review-queue index, where both sides added or moved entries: the landing kept both;
- the direct-agent spec files, where main had shortened the rule summaries this plan extends: the landing added the
  plan's sentences to main's shorter summaries, and shortened them further so the internal notes stay under their size
  limit. The rules' detail sections carry the plan's full wording, unchanged;
- the relaunch check that refuses a relaunch when a conversation report races Restart (R-8G7M0). As the report foresaw,
  main's split had put it in the internal notes of the new report-admission module. The landing moved it from there into
  the supervisor core's contract, as #5451 intended, with its text unchanged, and reworded that PR's history note to say
  where it came from.

#### Fixes made at landing

The spec-compliance review asked for one fix, which the landing made in #5456 without another review: the rule and
routing checks were rerun on the changed file and found nothing new. The product rule on which conversation a Restart
racing a clear resumes (R-BPTZ2) lists, in its detail, the checks Restart still makes after it has chosen. That list now
names the refusal #5456 adds when the old agent closes: while the agent runs and the clear still holds a prompt, Restart
refuses, to try again once the prompt has been sent. Before the fix, the list ended with "otherwise the brief window
above applies", which a reader could take to mean Restart goes on and the prompt is lost. The rule's summary line, which
you approved, is unchanged.

#### Review

The cross-plan review and the spec-compliance review ran on the rebased stack. The spec-compliance review ran in two
parts: the host's direct-agent, Restart and product rules, and the protocol and terminal-host rules with the change as a
whole. Both found the rule summary you approved for the Restart cutoff matching its approved wording exactly, and no
rule violated. The relaunch check's new place in the core's contract was judged right, because the comparison is part of
the core's Restart code and the direct-agent rules route their reviewers to the core's contract.

Both parts left record-only notes, beyond those the report already lists:

- the docs page on stopping, restarting and resuming does not yet list the new "prompts are waiting" refusal; nothing on
  it is untrue;
- the relaunch check's rule has a one-line summary and no explanatory text; a sentence there, and citing it by ID from
  the Restart rules that rely on it, would make it easier to follow;
- #5450's change (a clear's new conversation is shown only once it is saved) has no history entry, unlike the other
  three PRs; its reasoning is in the rule's detail and the code's documentation.

The reviewer of the first part lost part of its working context partway through. It re-read the review procedure and
every rule its findings rest on before judging further, as the procedure asks.

#### Things the report should now say differently

- The report says the stack was not rebased and lists three overlaps for the landing. The landing rebased it and worked
  through all three, as described above. The driver files did not conflict as text; only the spec files did.
- Among declined record-only wordings, the report says the Restart cutoff rule's list of later checks does not name the
  held-prompt refusal at close. The landing added it, as above.

#### Checks

Main gained code since the stack was based, in some of the same files, so the combination was tested at landing. Runtime
tests and clippy ran on the SSH test worker (arm64 Linux) on the rebased stack before the landing's one text fix. Each
test run went through the test recorder with the pinned nextest, and the run IDs are the recorder's:

- `cargo clippy --workspace --all-targets` and `cargo clippy -p farhelm --bins` (the shipped binary's feature set), both
  without `-D warnings`: only the warning main already has (the helm's unused notification-settings save);
- the host's library tests, `cargo nextest run -p farhelm-supervisor --lib`: run `77f18ce4`, 1970 passed (12 skipped,
  the usual fixture writers, helper children and measurements);
- the end-to-end direct-agent and Restart tests, `cargo nextest run -p farhelm --test e2e` with a filter selecting the
  tests whose names start with `direct_agents::`, `restart_with_resume::`, `host_relaunches::` or `session_lifecycle::`:
  run `e69b9471`, 147 passed. One test reported that the worker has no zsh, so it did not check its zsh case.

The landing's fix changed one paragraph of a product rule's detail and no code, so these runs still cover the merged
code.

Locally, on the rebased stack, and again after the fix where noted:

- `python3 -B scripts/spec-for check`: 0 errors and 236 warnings, the same count as main, at every PR of the stack and
  after the fix. The fix raised no new warning on its file, and the rule routing found no newly routed path.
- `cargo fmt --all -- --check`: clean.
- `dprint check` on the changed Markdown files: clean. The triage archive was left out: main's copy already has older
  entries dprint would rewrap, and those records are frozen; this stack's own appended entries are formatted.
- `python3 releasing/check-changelog.py format`: clean.
- `python3 -B scripts/check-test-sleeps.py`: no unexplained test delays.

Skipped: the full workspace battery, the helm, protocol and desktop suites and the GUI golden screenshots. The stack
changes only the host (the supervisor) and its specs, and the targeted runs cover the host's library and the end-to-end
paths through direct agents and Restart, where main's permission-request work and this stack meet. Hosted CI runs only
on demand and was not run.
