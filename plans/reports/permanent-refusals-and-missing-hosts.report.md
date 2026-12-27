### What this was about

A terminal or chat could keep showing a spinner when reconnecting required a repair. A deleted sandbox or container also
looked like a network outage. The maintainer chose to explain what can help while keeping automatic checks and existing
deletion safeguards.

### Things you should know

- A session that needs intervention shows **Session unavailable** and the reason. Farhelm recommends updating only for
  evidence of a newer version. Where it suggests deleting a session, Delete still has to verify that it can safely do
  so. If a failed chat run cannot be identified, a sandbox or container created for that session can prevent individual
  Delete. A shell tab still needs a manual Reconnect. Other sessions keep checking so they can recover after a repair.
- A host running an older Farhelm can still give a reason without saying whether waiting helps. Farhelm shows the
  ordinary retry state in that case.
- Once the provider confirms that the saved sandbox or container is gone, Hosts and the session card point to deleting
  that host. The advice can appear on the first connection attempt. It goes away if the evidence changes. A stopped
  container, uncertain account access, an unfinished creation or an outage alone never qualifies. Nothing is removed
  automatically.
- Confirmation that the environment is gone clears an obsolete Delete progress message and the count of sessions left
  there. A separate checkout cleanup warning stays visible.

### Open questions and possible follow-ups

No decision needed. The feedback about calling a terminal process a host remains open for launch, Restart and opening
another tab. These failures occur outside the reconnect path this plan covers. The plan explicitly left the confirmation
dialog for a reconnecting host unchanged. Deleting one session then can offer to delete the whole sandbox or container,
including other sessions and their files. It can suggest Resume or Update even when neither is available. Cancel and
wait for reconnection to delete only that session.

The launcher now keeps a registered host’s name separate from its connection status when laying out right-to-left text.
Review found a separate, older issue with new environments. A right-to-left recipe or place name can reorder nearby
words. Those labels have no connection status and fixing them involves separate recipe and place formatting across
several screens.

### The PRs

- [#7029](https://github.com/scode/farhelm/pull/7029/changes) explains terminal and chat refusals and preserves retries.
- [#7031](https://github.com/scode/farhelm/pull/7031/changes) distinguishes missing hosts from temporary outages.

### Checks run, reused and skipped

On Ubuntu 24.04 x86-64,
`python3 scripts/record-test-run.py … -- cargo nextest run --locked -p <package> … -E <selection>` covered the changed
boundaries. Screenshot checks used `scripts/check-gui-goldens.py --scene <selection>`.

- 61 protocol and client tests passed on `16218478` (`2e7f0e5c-01a5-4bdb-91f8-4b2e1da92408`). These components were
  unchanged by the later supervisor integration. The first helm build ran before that integration and failed on missing
  fields. The integrated run passed 56 helm tests, 327 GUI tests and four CLI tests on `750f07d8`.
- 535 supervisor tests passed on `30e16a03` (`3faeff25-de05-4345-96a2-a461d5e28ebb`). The five tests covering the
  revised saved-screen and shell-tab advice also passed on `750f07d8` (`6080f6d6-125f-4878-80c8-78c0b4c85a0a`). The
  remaining change to that draft was formatting.
- 37 provider and protocol tests passed on `ef3a5f6c` (`b0e482c1-594a-459c-984f-ac06df02930e`). Two checks covering
  stopped and missing containers passed on `7d485773`. Later changes were confined to the GUI. Two GUI builds exposed a
  lifetime error combining host advice and warnings. After fixing it, all 230 selected GUI tests passed on `76b58362`
  (`d0d680d0-17c4-4753-8e52-e3b889f4dccc`).
- After review, four supervisor tests on `c857161a` covered failed folder checks and chat deletion advice. All 37
  provider and protocol tests passed again on `126ca3e8` with the revised diagnostics. All 1,088 launcher and template
  tests passed on `094e0982`, including a right-to-left host name. The subsequent test comment has no effect on those
  results.
- After the wording review, nine supervisor tests passed on `c484fd70`. The final tip `d7264c8d` kept that supervisor
  code and passed 231 GUI tests and 37 provider and protocol tests. Earlier runs still cover unchanged retry logic,
  lifecycle guards and the launcher.
- Selected screenshot comparisons passed on `750f07d8` and `76b58362` for the terminal, chat, host rail, Hosts panel and
  unavailable session cards. The later edits left those scenes unchanged. Formatting, spec, agent instructions,
  changelog, test delay and TODO checks passed. The full suite and live accounts were skipped because the fixtures
  exercise provider answers, repair and failure paths under controlled conditions.

Additional recorder IDs, in run order within each group

- First helm compile failure `57b7b6d5-d47a-41ee-bfd7-c37a55328bd9`, integrated helm
  `3eed5311-1c3f-4eca-9672-647a759d6b51`, GUI `c0299c18-0120-484f-a92a-cce01e8b5581`, CLI
  `351e6688-b4b9-4f2e-a05c-7f0cf7e4e538`.
- GUI compile failures `eb8538bb-682c-4a19-a1ce-5c0160204b69` and `f4107beb-3723-46b6-8b5a-f65da42896a5`. Stopped
  container `dc71859b-632f-4672-bc69-929b82bffef5`.
- Screenshots `0b394e0c-b95c-48a5-b255-550bc1fe5e30` and `bd25c4ec-f038-45e8-9713-5ff595eda066`.
- Review corrections, supervisor `24a721ea-20a2-4681-a0f8-6e24f6233e40`, providers
  `dc6337f7-01bb-4a6d-b1d7-13caf88afa69`, launcher `2b64f21c-fe10-4864-b9fd-a7415249400b`.
- Final wording, supervisor `dd8bde79-4a25-43c4-97e9-2804e76e075a`, GUI `8a4415ea-328e-4fb2-8a45-c6c63f06fef0`,
  providers `6b222b6a-da21-48f0-897c-e6027e22636e`.

### Review gate

Opus at high effort reviewed both drafts. Findings were resolved, including correcting advice after a saved screen fails
to load and removing stale retry wording in Settings.

The full spec review found corrections to the failed chat and folder explanations, historical provider messages,
launcher text layout, protocol summaries and comments. Independent delta review verified the corrections. I replaced one
remaining test comment with a reference to the deletion guard and verified that locally.

Gemini 4 Neon reviewed the wording across both drafts. I clarified what to do in Hosts and how Farhelm describes a
failed connection. I kept the warning about individual Delete and made the advice in older error messages conditional on
what Hosts says now. I verified the final wording and matching test changes locally.
