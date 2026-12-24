# A checkout launch fails when a Git hook changed a file in the ready checkout that upstream also changed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm keeps a checkout ready per repository so that new sessions start faster. If the user's own Git hook edits or
adds files whenever a repository is cloned, that ready checkout is already modified. When upstream has since changed one
of the same files, the new session ends in an error with a filled folder and no agent, and Restart is refused. Without
the ready checkout the session would have started.

## Details

Bucket: `other`. The launch fails visibly, the folder holds only machine-made content, and creating again works. It
needs a hook that changes files plus an upstream change to the same path.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-launch-2/f1`, `checkouts-3/f5`. Source and contract analysis only, unless
the text says otherwise.

Coverage check when recorded: R-WM8AM ('a dirty spare is not refused for being dirty'), R-N5ZT0 and R-DZ855 describe the
behavior, and a test pins it. None of them says that failing the launch is accepted or why. R-8DTSD's reason ('a take
must not ... fail after the move') points the other way.

Location: `crates/farhelm-supervisor/src/spare_take.rs:182-187`

take_with_rename (crates/farhelm-supervisor/src/spare_take.rs) checks Git's version, the claim, the remote and branch
facts, the fetched tracking branch and that HEAD is its ancestor. It then moves every entry into the session's folder
and runs `git merge --ff-only` there (:182-187). Nothing before the move asks whether the work tree is clean: a grep of
spare_take.rs, spare_checkouts.rs, spare_build.rs and service/spare_builder.rs for git status, diff-index and
update-index found nothing. Git refuses a fast-forward that would overwrite a local modification, and by then the
fallback to an ordinary clone is gone, so the clone stage fails and the attempt may not be repeated. The shipped test
spare_take_final_merge_failure_retains_checkout_and_refuses_restart (crates/farhelm-supervisor/src/launch.rs:7839) pins
exactly this and says in its comment "A user hook may dirty files in the earlier clone". An untracked file made by a
hook, at a path upstream later adds, should fail the same way; no test shows that one.

Route: the prepared checkout is on by default (R-EPYQH). It is cloned in the background with the user's Git hooks and
filters running (R-ZDHZA), so a post-checkout hook from core.hooksPath or a Git template that edits a tracked file
leaves it modified. The user then creates a session with a checkout of that repository after upstream changed that file.
The failed take uses up the prepared checkout, so the next create clones normally, but a new one is then prepared and
the failure can return.

How to verify: read the function in order, or run the named test. Not observed in execution here. Fix: before the first
move, decline the take when the spare has local changes or untracked files that the update would touch, with a bounded
query like the others there. Declining is safe because the destination is still empty.

Confidence: confirmed for the failure and its handling; how often users have such hooks is not known.

possible_cover: R-DZ855 (CONTRACT/checkouts.md): "A spare take failing after any entry has moved keeps the partial
content and refuses automatic repetition." It says what is left after such a failure, not that a create should fail
here, and its detail section accepts nothing. R-KTMR7 (same file) points the other way: an "unexpected or structurally
unusable spare falls back to the ordinary cache-and-clone path before any content moves". R-WM8AM
(`crates/farhelm-supervisor/src/checkouts/INTERNALS.md`): 'a dirty spare is not refused for being dirty.' R-N5ZT0 (same
file) prescribes the final fast-forward. They describe the behavior and don't call the failed launch acceptable. R-8DTSD
(`crates/farhelm-supervisor/src/checkouts/CONTRACT.md`) gives as its reason that 'a take must not keep removed commits
through a no-op fast-forward, or fail after the move'.

The pre-move checks (`spare_take.rs:104-147`) are the tracking ref, the remote HEAD, ancestry, the destination and mount
crossings. Everything needed to see the conflict is available there, when falling back to a clone is still allowed
(R-9ZF76).

A narrower fix: before the first move, list the paths that differ between HEAD and the tracking ref, and decline only
when one of them is modified or untracked in the claimed checkout. A dirty ready checkout without a conflict is then
still taken. R-WM8AM and the test would need the edit.
