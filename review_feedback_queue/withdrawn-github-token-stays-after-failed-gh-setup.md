# A withdrawn GitHub token stays on a sandbox or container after its GitHub CLI setup failed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Delivering a GitHub token to a sandbox or container host also sets up the GitHub CLI's Git helper there. If that setup
fails or times out and the user then chooses None, the token stays on the host. Agents started there keep receiving a
token the user withdrew, and Farhelm shows the delivery as clean (the warning even clears).

Narrowed: the same leftover on a host without the GitHub CLI, which needed no failure, is fixed. A missing GitHub CLI
now counts as a completed delivery (R-3241S), so None removes the file. That does not reach a token an earlier Farhelm
already left behind this way: its delivery record says the file is absent, so a host still on None keeps the file until
a token is chosen and removed again.

## Details

Bucket: `highest`. A GitHub token the user withdrew stays on the host and goes into every later agent there, with no
warning. The route uses shipped controls, but needs `gh auth setup-git` to fail or time out on the host just after the
token file was installed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-credentials-1/f1`, `helm-credentials-2/f2`, `helm-provisioning-3/l6`.
Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-GEKT5 (crates/farhelm-helm/src/credentials/CONTRACT.md) prescribes the stamp ('failure
leaves the slot unknown or at its previous successful stamp') but does not mention or accept the leftover token. R-42X20
calls removal best effort, but promises that the host 'reconciles Farhelm-managed credential files at its next
connection', which never happens here.

Location: `crates/farhelm-helm/src/provisioning/credential_delivery.rs`, `apply_github_token`.

`apply_github_token` (`credential_delivery.rs`) compares record.github with the wanted stamp, syncs the file, then on a
provisioning (recipe) host runs `setup_github_git`. If that step fails or times out, it returns Err AFTER `sync_file`
installed the token and BEFORE record.github is updated. `forget_before_send` does nothing on provisioning transports,
so the durable stamp keeps its previous value. Sequence: (1) the host connects (or is set up) with GitHub None: the slot
removes the file and records Some(Absent); every recipe host set up without a GitHub token is in this state. (2) recipe
edited to select token T, host reconnects: file installed, the gh setup fails, Err, stamp still Absent. (3) recipe
edited back to None before a delivery succeeds, host reconnects: wanted Absent == recorded Absent, so nothing is
removed, the pass is clean and entry.warning clears the gh warning. `<state_dir>/github-token` stays and the supervisor
injects it into every new child (R-865TB, R-EWAC4). No race is needed. Once the recipe says None, Settings also allows
deleting the credential.

Breaks R-GNY02 and R-42X20 (`CONTRACT/environments-credentials.md`) and R-EAJ19.

Spec conflict to surface: R-GEKT5 (module contract) prescribes that a failure leaves the slot 'unknown or at its
previous successful stamp'. When the previous stamp is Absent that is false, since the file now exists, and following it
produces this bug. Under R-STXSN the product part governs, so R-GEKT5 needs correcting with the code, as does the
GithubStamp doc comment.

Test gap: `a_failed_gh_setup_keeps_the_file_and_retries_only_the_unfinished_slot` (`credential_delivery_tests.rs`)
starts from an unknown stamp and never selects None afterwards.
`github_delivery_replaces_on_push_and_removes_on_reconnect` removes a token, but only after gh setup succeeded, so its
stamp was Token. Neither can see this.

Verify: read `apply_github_token` with record.github = Some(Absent), T selected, a failing `setup_github_git`, then
selection None. Fix: when the previous stamp is Absent, make the slot unknown before installing on a provisioning host
(unknown is not a Token either, so the gh helper setup still reruns); add a test of None, then token with a failed
setup, then None, asserting the file is gone.

Confidence: confirmed by source (not executed). Route: recipe editor GitHub choice None -> token -> None with a
reconnect after each, on a host whose `gh auth setup-git` fails or times out.
