# A checkout launch fails when the repository moved an existing tag since the ready checkout was made

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Many repositories have tags that move, such as `nightly`, `latest` or `v1`. Farhelm keeps a checkout ready per
repository, on by default. If such a tag has moved since that checkout was prepared, updating it likely fails, and the
new session ends in an error that Restart can't repair. Creating the session again works until the tag moves again, so a
repository with a nightly tag could fail the first launch of each day.

## Details

Bucket: `high`. A visible failure of an ordinary create, on by default, for a common kind of repository, returning each
time the tag moves. The Git behavior was read from its manual and not run.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-launch-2/f2`, `checkouts-3/f1`. Source and contract analysis only, unless
the text says otherwise.

Coverage check when recorded: R-VVXAA ('A failed spare fetch fails the clone stage visibly, without another clone or
credential prompt') covers how a failed fetch is handled, not that a moved tag should make it fail. R-E3XBD prescribes
the exact command, without forcing tags.

Location: `crates/farhelm-supervisor/src/spare_take.rs:88-104`

take_with_rename (crates/farhelm-supervisor/src/spare_take.rs, :88-104) updates the prepared checkout with
`git ... fetch --prune --prune-tags <remote>`, without --force. Git's manual (git-fetch, PRUNING) says --prune-tags "is
equivalent to having refs/tags/*:refs/tags/* declared in the refspecs of the remote", which has no leading +. So the
fetch covers every tag, not only new ones. Since Git 2.20 "any updates will be rejected without + in the refspec (or
--force)" (git-fetch, \<refspec>), and the 2.20.0 release notes say such fetches "will fail without '--force' with this
version". run_preparation_child_process (launch.rs, about :3340) turns any nonzero exit into an error; take returns it
with `?`, so the fallback clone in run_checkout_preparation (launch.rs, about :2990) is skipped and the clone stage
fails. The prepared checkout does have the tags: it is an ordinary clone (clone_from_repo_cache, launch.rs, about :3215,
passes no --no-tags). Farhelm's own cache fetch in the same file does force them (`+refs/tags/*:refs/tags/*`,
init_and_fetch), so an ordinary clone is unaffected and the two paths disagree.

Tests: SpareFixture::advance (launch.rs, about :7145) adds new-tag and deletes old-tag but never moves an existing tag,
so spare_take_updates_refs_filters_and_hooks_in_final_folder passes. Any fixture tag moved between the clone and the
take would exercise this.

Fix: pass the tag refspec forced, as the cache fetch does, or add --force. The forced form matches the stated aim of
mirroring upstream.

Confidence: likely. The code path is confirmed from source and the Git behavior rests on its installed 2.43 manual and
release notes; it was not run. One sentence in the same manual section still says --prune with --prune-tags will
"force-update those tags that differ", which contradicts the two statements above. Running that fetch once against a
moved tag on Git 2.20 or later would settle it.

possible_cover: R-VVXAA (CONTRACT/checkouts.md): "A failed spare fetch fails the clone stage visibly, without another
clone or credential prompt." It fixes how a failed fetch is handled, not that a moved tag should be one. R-E3XBD
(checkouts/CONTRACT.md) prescribes the exact command, so the rule needs the same correction; it says nothing about moved
tags. R-303V6 sends upstream changes to branches back to an ordinary clone and does not mention tags.

More on the Git evidence: two texts say that `--prune-tags` overwrites changed tags, the PRUNING section ('force-update
those tags that differ') and the option's help string ('prune local tags no longer on remote and clobber changed tags').
The reviewers read both as left over from before Git 2.20. The installed Git 2.43.0 binary contains the unforced refspec
string `refs/tags/*:refs/tags/*` and the message 'would clobber existing tag', which fits a rejection, but strings alone
don't prove which path `--prune-tags` takes.

After the failure `launch.rs` (about :2996) records the preparation as Failed at the clone stage, which is never
restarted (about :2945-2962). The next create clones normally because the ready checkout was used up; a new one is then
prepared. A fix also has to update R-E3XBD's command and the test's argument assertion (`launch.rs:7276`). To verify,
extend `SpareFixture::advance` so that it re-points an existing tag, then expect the take to succeed with the tag
updated.
