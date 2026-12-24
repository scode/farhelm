# A withdrawn GitHub token is never removed from a sandbox or container without the GitHub CLI

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a sandbox or container host whose image has no GitHub CLI, choosing a GitHub token and later choosing None leaves the
token on the host. Agents started there keep receiving a token the user withdrew, and Farhelm shows the delivery as
clean (the warning even clears).

## Details

Bucket: `highest`. A GitHub token the user withdrew stays on the host and goes into every later agent there, with no
warning. The route is deterministic and uses shipped controls on a host without gh, which the product supports.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-credentials-1/f1`, `helm-credentials-2/f2`, `helm-provisioning-3/l6`.
Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-GEKT5 (crates/farhelm-helm/src/credentials/CONTRACT.md) prescribes the stamp ('failure
leaves the slot unknown or at its previous successful stamp') but does not mention or accept the leftover token. R-42X20
calls removal best effort, but promises that the host 'reconciles Farhelm-managed credential files at its next
connection', which never happens here. R-3241S keeps the token file on a host without gh while a token is selected, not
after it is withdrawn.

Location: `crates/farhelm-helm/src/provisioning/credential_delivery.rs:2163`.

`apply_github_token` (`credential_delivery.rs:2163-2210`) compares record.github with the wanted stamp, syncs the file,
then on a provisioning (recipe) host runs `setup_github_git`. If gh is missing (exit 42 in `backend.rs`
`setup_github_git`) or that step errors, it returns Err AFTER `sync_file` installed the token and BEFORE record.github
is updated. `forget_before_send` (2122-2136) does nothing on provisioning transports, so the durable stamp keeps its
previous value. Sequence: (1) the host connects (or is set up) with GitHub None: the slot removes the file and records
Some(Absent); every recipe host set up without a GitHub token is in this state. (2) recipe edited to select token T,
host reconnects: file installed, gh missing, Err, stamp still Absent. (3) recipe edited back to None, host reconnects:
wanted Absent == recorded Absent, so nothing is removed, the pass is clean and entry.warning clears the gh warning.
`<state_dir>/github-token` stays and the supervisor injects it into every new child (R-865TB, R-EWAC4). Deterministic:
no race and no lost command. A failed or timed-out `setup_github_git` after the install does the same. Once the recipe
says None, Settings also allows deleting the credential.

Breaks R-GNY02 and R-42X20 (`CONTRACT/environments-credentials.md`) and R-EAJ19.

Spec conflict to surface: R-GEKT5 (module contract) prescribes that a failure leaves the slot 'unknown or at its
previous successful stamp'. When the previous stamp is Absent that is false, since the file now exists, and following it
produces this bug. Under R-STXSN the product part governs, so R-GEKT5 needs correcting with the code, as does the
GithubStamp doc comment.

Test gap: `github_without_gh_keeps_the_file_and_retries_only_the_unfinished_slot` (`credential_delivery_tests.rs:1559`)
starts from an unknown stamp and never selects None afterwards.
`github_delivery_replaces_on_push_and_removes_on_reconnect` removes a token, but only after gh setup succeeded, so its
stamp was Token. Neither can see this.

Verify: read 2163-2210 with record.github = Some(Absent), T selected, available == false, then selection None. Fix: when
the previous stamp is Absent, make the slot unknown before installing on a provisioning host (unknown is not a Token
either, so the gh helper setup still reruns); add a test of None, then token without gh, then None, asserting the file
is gone.

Confidence: confirmed by source (not executed). Route: recipe editor GitHub choice None -> token -> None with a
reconnect after each, on an image without gh, which the product supports with a warning (R-3241S).

The None stamp comes from `resolve_github` (`credential_delivery.rs:2615-2619`). The gh check and its failure are in
`crates/farhelm-helm/src/provisioning/backend.rs:2782-2798`. The doc comment on GithubStamp says a missing gh leaves the
stamp 'unknown/previous'; 'previous' is the harmful case. The existing test asserts `record.github.is_none()` after the
failure, a state from which a later withdrawal would work.

Possible cover: R-GEKT5 (`crates/farhelm-helm/src/credentials/CONTRACT.md`) prescribes the stamp ('failure leaves the
slot unknown or at its previous successful stamp') but does not mention or accept the leftover token. R-42X20 calls
removal best effort, but promises that the host 'reconciles Farhelm-managed credential files at its next connection',
which never happens here. R-3241S keeps the token file on a host without gh while a token is selected, not after it is
withdrawn.
