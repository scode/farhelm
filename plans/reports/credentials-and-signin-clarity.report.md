### What this was about

Saving credentials for an offline SSH host looked like a delivery fault. An invalid endpoint could get a generic format
error even when only the port was wrong. And a second SSH prompt looked like the first answer had failed.

### Things you should know

Farhelm now tells you when it saved the choices offline and will send them on connection. If the host first identifies
itself or gets replaced while settings are open, an earlier offline save says “Credentials saved. The host was offline,
so this save sent nothing.” That describes the choices saved for the original host entry. Reopen Host settings to check
what the current host has selected and reapply any missing choices. If the connection drops during delivery, Farhelm
confirms the save but cannot tell whether the host received it. Check that the host reconnects before relying on the new
credentials.

The same endpoint addresses work as before. The error now points out whitespace, a bad host or a bad port without
repeating the address. A saved host's prompt explains that sessions sign in separately from setup and updates. Farhelm
still disables SSH agent forwarding. For Git over SSH, keep the SSH key on the remote host. For github.com over HTTPS,
select a GitHub token in Host settings → Credentials.

### Open questions and possible follow-ups

I recommend stopping here for this group. The shared endpoint check covers both recipes and host settings. The two
remaining reports concern creating a token without leaving a form and discovering a missing token when cloning a private
repository. Neither is a wording change to an existing save. If you continue, investigate the missing-token case first,
including how to distinguish a private repository from an incorrect address before suggesting a token.

### PRs

- [#7380](https://github.com/scode/farhelm/pull/7380/changes) explains offline saves and endpoint errors.
- [#7383](https://github.com/scode/farhelm/pull/7383/changes) explains SSH prompts and Git access.

### Checks run, reused and skipped

The first PR passed 112 backend and 102 host settings tests. The second passed 191 GUI tests covering sign-in, Add host
and settings. I reused the backend results because the second PR changes no backend code. I checked the full screenshot
set on each PR and inspected 2 and 24 changed pictures. The final full screenshot update passed. I inspected all 14
revised images in both themes before publishing them. I skipped unrelated runtime suites because the changes are
confined to these forms and their replies.

Recorded checks used `cargo nextest run --locked --lib` with filters for the affected modules and
`python3 scripts/check-gui-goldens.py --jobs 16 --update` for screenshots. The plan log holds the full run IDs. On
`7f9dd664`, the backend run was `a0a76264`, host settings `9095851d` and screenshots `f6bd7fce`. Only the spec summary
and screenshot references changed afterward in that PR. On `b018ea32`, screenshots were `70e84a95`. On `1e29241d`, the
final GUI and screenshot runs were `909e620d` and `cd83f6a6`. Only screenshot references changed afterward.

Changed files passed formatting. Changelog, TODO, instruction and test-delay checks passed. The spec checker reported
the same two references to a missing rule in the separate terminal plan on the unchanged base. Six unrelated files
failed repository-wide formatting. I left those files alone because they belong to other work.

### Review gate

Independent review caught a delivery promise that survived a host change and missing screen reader guidance. Both fixes
passed review and have regression tests.

The whole stack was reviewed, then corrected locally to clarify the offline save summary and a Git help comment. Wording
review led to two changes. Add host now says where to keep the SSH key, and Credentials explains the token without
repeating the configuration advice. I kept the requested wording after a host identity change because it explicitly says
the save sent nothing and makes no promise about future delivery.

### Landing

Saving credentials checks the host identity when saving. Farhelm learns whether delivery has a route when it publishes
the saved choices. A connection can disappear in between. The three-part independent review found the description put
both checks at save time. I corrected the contract and code comment locally against the reviewed behavior. Losing a
route later still does not establish delivery. The Hosts changes and earlier SSH messages keep their own warnings,
including when someone cancels sign-in.

This round covers prompts and forms, terminal input and scrolling, Hosts, credentials and sign-in, and command-line
errors. I compared all five stacks with one another and intervening changes on main, independently of a second review
covering the same changes. I kept each plan's removals in the shared task list and effort index.

`python3 -B scripts/spec-for check` passed on the rebased stack. Rust formatting, instruction links, test delay
rationales, changelog format and task assignments passed on the combined tree. Two earlier plans
(save-template-recreated-original and uninstall-manual-advice) cite a missing Testability and tests heading. Neither
plan changed here. The SSH worker was unreachable, so I used x86-64 Ubuntu boats. The recorder ran
`cargo nextest run --locked -p <crate> --lib -E 'test(/<filter>/)'` with four slots and no retries.

- On d16cd5d9 all 3,055 selected GUI tests passed without runtime skips (`farhelm-gui`,
  `direct_agent::|terminal::|voice|hosts::|credential|sign_in`, 256513fa-c585-4b55-aa4d-e867134f603d). Later edits
  affected screenshot references, prose and a helm fixture. Before the fixes,
  `an_oversized_restore_keeps_the_foot_for_other_commands` (758498c0-eff7-4535-95dc-07944af91d20) and
  `a_voice_upload_leaves_enter_to_the_user_for_unknown_status` (aedece79-d5af-42d5-8e3b-c2e9e69442d3) reproduced the
  menu and dictation problems.
- For `farhelm-helm`, `provisioning::|credential_delivery`, an interrupted attempt gave no usable result or recorder ID.
  On 67fc0774, 632 of 633 passed (599973cb-b323-4780-9f95-44f6a3e52d4f). The wake test
  `automatic_updates_wake_without_a_window` passed in isolation (ac1f60a6-953b-4ce5-9944-774c36072886). After isolating
  the first connection in the fixture, all three `automatic_updates_wake|automatic_failed_run_is_not_retried` tests
  passed on a9600db7 (b571e404-16ef-4d3b-8c10-11642faa3194). No runtime skips.
- `python3 scripts/check-gui-goldens.py` caught two empty permission menu changes
  (d1699e25-e864-4123-bc06-7274023e0daf). I inspected both after a full `--update`
  (8b023c25-54c3-428e-82ee-89e23b77ab67). The full comparison passed on ade4819d (2ad95b21-2f36-4b97-93b3-f40146b2e754).
  Only comments and spec text changed afterward.

I skipped the full workspace and on-demand CI. The checks above cover the interactions and landing fixes. The delivery
checks still cover unchanged behavior.
