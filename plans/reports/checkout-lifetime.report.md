### What this was about

A user or agent can create a linked Git worktree beside a managed checkout. Deleting the last session in the checkout
can move the repository to Trash and break Git in the other worktree. Permanently deleting the checkout can destroy
commits stored only there, even ones made in that other worktree.

### Things you should know

The maintainer chose to keep the existing behavior and document who manages those dependencies. Farhelm provides each
managed session resource for its specified lifetime. The user is responsible for outside dependencies such as linked
worktrees, symlinks and detached processes. Farhelm cannot tell from a checkout what else needs it or for how long.

Sessions in the checkout or its canonical subdirectories still hold it even after exit. The rules for stopping a
session's own processes and protecting working folders still apply. No new warning or check was added.

### Open questions and possible follow-ups

None.

### PRs

- [#6908](https://github.com/scode/farhelm/pull/6908/changes) clarifies managed resource lifetimes.

### Checks run, reused and skipped

I checked the reference and archive rules against the code. `python3 -B scripts/spec-for check` returned 386 warnings
and no errors. The warning filter found none on the edited rules. Only two warnings named changed files. Both flag
phrases in unrelated, unchanged rules on filesystems and Clone, which this decision leaves alone. The instruction
checker, whitespace check and Markdown formatting passed on the edited text. The full triage archive still fails
formatting on older entries. I left those alone because they are frozen. I reused the structural checks from dd49a6a6
because the only later change added the PR link to the archive. Runtime tests were skipped because the change only
affects documentation.

### Review gate

Opus High found that the reason for the decision was missing and that the detached process example could obscure the
cleanup rules for the session's own jobs. Both points are now explicit. No in-app wording changed, so the user-facing
text review did not apply. Spec review deferred to landing (#6855).
