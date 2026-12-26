### What this was about

After 20 seconds an SSH host could keep saying it was being removed even after removal failed. Forget this host could
show a timeout in the question while the work continued. The decision was to close the questions at that point and show
the outcome in Hosts for both actions.

### Things you should know

A refusal within 20 seconds stays in the question. If the helm says work continues, the host row shows progress until
the host disappears or the reason for failure arrives. When Hosts is closed, a window notice names the host and opens
its row on request. Dismissing progress doesn't silence a later failure. An unrelated command can leave a separate
message on the same row.

Only the latest Remove or confirmed Forget on that host can report back. A retry supersedes the earlier attempt even if
the host is busy. Reconnecting restores the helm's current result. Restarting the helm can lose that message. Nothing
changes which containers or sessions Forget can discard.

### Open questions and possible follow-ups

- At the next docs refresh, clarify Retry in the Tensorlake sandbox and Manage hosts guides. When Farhelm already knows
  the sandbox has sealed itself for deletion, a failed deletion can show Retry. Without a known seal, a failed
  whole-sandbox Delete restores ordinary rows and gives the reason in the reply or, if late, the bell. The guides
  overstate when Retry appears. This plan leaves guide edits to the docs flow.
- An existing notice issue remains outside slow removal. If a launch prevents Remove from starting, its message can keep
  a later Retry error banner up after a settings save clears the Retry error. Separating those two ordinary messages
  would change notice handling beyond this plan.

### PRs

- [#6945](https://github.com/scode/farhelm/pull/6945/changes) reports how slow SSH Remove and confirmed Forget end.

### Checks run, reused and skipped

Linux nextest runs used four slots and no retries. The counts below are per selection and overlap.

- `cargo nextest run --locked -p farhelm-helm -E 'test(/forget_host|remov|late_.*(delete|failure)|ui_channel|http_contract|config_bundle/)'`
  passed 243 tests on 5c496e21 (df44399d-870f-440a-b918-033a92506cc5). This covers disconnects, locks and late results.
  The earlier draft passed 242 (703d07cf-4f64-406b-8a15-f56525c79075). The same command with
  `-E 'test(user_environment_delete::)'` passed all 16 on 63611cec, including sealed and unsealed deletion
  (61ac1a60-6c66-481d-8023-361cdcfb7bdd).
- `cargo nextest run --locked -p farhelm-gui -p farhelm-desktop -E 'test(/hosts::|main_view_tests::|operations_tests::|notices::|local_host::|removal|remove_host/)'`
  passed 547 tests on 63611cec (729672b1-1392-4045-b832-d7b5b93d7084), after 546 on the first draft
  (2dbcd795-e2f1-499a-ba5c-5bfc7a04ec77). `cargo nextest run --locked -p farhelm-proto -E 'test(ui_channel::)'` passed
  19 on both the first draft (235d81b4-66c3-4d45-b4cf-0ebb8736fa41) and 63611cec (27499411-98f1-4831-bc46-6949097e8aa5).
  The wire format hasn't changed since.
- `python3 scripts/check-gui-goldens.py --jobs 16` passed all eight jobs on 63611cec
  (5b7e8766-18a9-4c00-aa4f-bf8eab686620). No existing scene renders the later changed advice or overlaps the notices. I
  reused the broader runs above and reran the affected tests.
- `cargo nextest run --locked -p farhelm-helm -E 'test(forget_host::)'` passed 19 on f17c8880
  (0897beeb-b951-4c55-9485-04a1055b809e) after correcting late advice.
  `cargo nextest run --locked -p farhelm-gui -E 'test(hosts::notice_tests::)'` passed 13 on 5c1e84f5
  (838fc8ce-7a1e-4cd4-9a1e-d22d5878e49e), including both orders of overlapping notices.
- After the wording changes, `cargo nextest run --locked -p farhelm-helm -E 'test(/forget_host::|late_ssh_removal/)'`
  passed 21 on 6b231fe0 (aae86a5a-f65b-41cc-b22a-7bc96680a832). Only rustfmt braces and wrapping changed afterward. The
  wording changes left the earlier runs' logic and rendering intact.
- `cargo clippy --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto -p farhelm-desktop --all-targets -- -D warnings`
  passed on 63611cec. Reruns for the two changed crates passed, helm on f17c8880 and GUI on 5c1e84f5. Formatting,
  whitespace, instruction, test delay, changelog and spec checks passed with existing spec warnings. No live provider
  runs. Controlled delays and fake hosts let us test the exact deadline and both reply orders.

### Review gate

Opus High found that other work could hide a late failure and that reconnecting could mislabel Forget. Both are fixed.
The whole plan was reviewed, then verified via delta review after corrections to the specs, late advice and notice
lifetime. Gemini 4 Neon High found four wording issues. I clarified the unknown outcome, the advice for an unavailable
machine and what changed after the question opened, and capitalized the standalone errors. I verified these copy changes
locally.
