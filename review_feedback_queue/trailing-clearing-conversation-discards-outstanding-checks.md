# Clearing a conversation discards outstanding checks of possible child work and can re-enable idle suspension

Reviewed commit: 4202cc9c28b46500c00eb1f7758f80980186f53e

## TLDR

An environment can begin counting down to automatic suspension after /clear even though Farhelm never established
whether an earlier worker is still running.

## Details

Review codex-9/l7 at 4202cc9c28b46500c00eb1f7758f80980186f53e

At range end crates/farhelm-supervisor/src/direct_agent/codex/children.rs:534-556,608-631,706-710 makes provisional
activity incomplete pending a metadata check and preserves uncertainty if the check fails. codex/open.rs:219-245 allows
clear with checks pending. At :303-310 it cancels the check and children.rs:666-679 discards unlinked entries including
Needed and Sent, without retaining lost. A later reply cannot settle coverage (codex.rs:1128-1131). With no other
uncertainty, runtime.rs:3195 and crates/farhelm-helm/src/environment/auto_suspend.rs:27-30 treat coverage as complete.
R-N0Z5E requires incomplete reporting and R-AM9XZ uses it even without confirmed work. Preserve lost on abandonment of
unresolved activity or finish checking under the previous root. Check clear with a provisional activity still queued for
metadata, comparing the timeout path. This concerns uncertainty alone and requires no commands after clear. The later
clear integration activates the roster behavior.

Suggested bucket: other, incorrect idle eligibility on overlapping clear and metadata checks. Confidence: confirmed from
the source transition for an outstanding check at clear commit. No observed timing or actual suspension claimed.

Possible coverage: none

### Related report from codex-8/f1

After clearing a conversation, the user can immediately suspend a sandbox without the warning that Farhelm still cannot
account for possible workers. This does not require an idle timer.

Review codex-8/f1 at 4202cc9c28b46500c00eb1f7758f80980186f53e

Additional route for codex-9/l7. crates/farhelm-supervisor/src/direct_agent/codex/open.rs:303-310 and
codex/children.rs:666-679,706-711 leave no uncertainty when the only evidence was the abandoned lookup.
runtime.rs:3194-3195 exports both flags false. With the new root Idle and a successful complete listing of an otherwise
quiet host, crates/farhelm-proto/src/lib.rs:1672-1681 returns false for both predicates.
crates/gui/farhelm-gui/src/session_list/environment.rs:324-325,591-609,644-650 uses those predicates for ordinary
Suspend from either surface. CONTRACT/tensorlake-hosts.md:342-350 R-0QQ0X requires a warning even on Idle when
observations are incomplete. Check both UI entry points after that transition. Preserve the driver's incomplete flag
until resolved.

Suggested bucket: other, missing warning before a reversible pause. Confidence: confirmed by static analysis of that
state transition only.

Possible coverage: Merge with codex-9/l7 as an additional user-visible consequence of the same cause.
