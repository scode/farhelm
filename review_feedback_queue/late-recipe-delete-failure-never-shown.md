# A recipe deletion that fails after 20 seconds keeps saying that the deletion carries on

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user deletes a recipe whose images are on a slow host. After 20 seconds the list says that the cleanup did not
finish in time, that the deletion carries on, and that they should delete again later to see why if the recipe is still
listed. If the cleanup then fails, nothing changes on screen. The user cannot tell waiting from failed, and is not told
how long 'later' is.

## Details

The doc comment of `delete_recipe` (`crates/farhelm-helm/src/environment/recipes.rs`, about 1268-1300) says that a late
failure keeps the row and reaches only the helm's log. The app keeps the words of the 504 answer on the recipe and draws
them in the error color (`crates/gui/farhelm-gui/src/settings/recipes/build.rs`, `refusal_line`). They go away only when
a new build or a new request for that recipe starts. The recipe views that the helm pushes carry no deleting or failed
state. While the deletion runs, the row still offers Edit, although the helm refuses to save then.

To verify, follow a late error from `delete_recipe` and look for a pushed state.
`a_delete_that_carries_on_closes_the_editor_and_the_row_says_so` in `settings/recipe_leave_tests.rs` pins the present
words. A fix pushes 'Deleting' and 'Delete failed: <reason>' as recipe state, as hosts already do, and draws the first
as ordinary status.

Confidence: confirmed from source.

Suggested bucket: `other`. It needs a slow cleanup that also fails, and the message does name a way to find out.

Possible cover: R-KF51V and R-M101V specify that a late failure reaches only the log and that deleting again shows why.
Neither gives a reason or calls it accepted. `late-delete-replace-failure-only-logged.md` and
`late-whole-environment-delete-failure-only-logged.md` are the same kind of gap for sessions and environments, with
other code and rules.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.

On a machine whose connection hangs, the advice to delete the recipe again to see why never works. The deletion first
checks the host, and each Podman command may take 30 seconds (`crates/farhelm-helm/src/environment/podman.rs:32`), so
the reason always comes after the answer. The user gets the same sentence every time and is not told which machine is
the problem. The result kept on the recipe should name the host. `recipe-delete-names-host-by-number.md` concerns the
words of a reason that does arrive.

## Review through 4ef2ac63

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

Deleting again can keep saying cleanup is still running, without ever showing the reason.

### Source from `sandbox-build/l8`

Change under review: 633f8b1e01d719c2732b2df1422dd6bb045206ad

Location: `crates/farhelm-helm/src/tensorlake/build.rs:1816`

In crates/farhelm-helm/src/tensorlake/build.rs:1814-1832 the 15s deadline reaches only the ID sweep (1494-1503,1575-80).
A pending create's lookup at 1164 and a set-aside lookup at 1270 can each take the ordinary 30s, and retired deletions
at 1616-18 receive no deadline. A persistent 25s failed lookup retains the pending record and beats the 20s reply on
every retry. See R-D6B9J, R-KF51V. The new test uses two recorded IDs with fast requests. Bound each provider wait with
the remaining shared time, preserve ownership writes and return an ordinary retryable failure when exhausted. The
omissions for pending lookups and retired snapshots existed before this change, which introduced the partial bound.
Later key work extends it to set-aside machines. The contract check also shows why the summary would allow this case.
crates/farhelm-helm/src/tensorlake/INTERNALS.md:182-183 requires waiting and retaining the builder but omits both the
30s termination bound and Delete's 15s shared budget at 910-915. Amend the summary alongside the fix so it rules out
independently bounded waits that exhaust the reply window.

Suggested bucket: other, repeated diagnostics failure under slow provider responses

Confidence: confirmed by source

possible_cover: Synthesis with sandbox-keys/l2 confirms the set-aside case overlaps. The active pending lookup at 1164
is independently sufficient. Treat retired deletion separately (key-storage/l6 per sandbox-keys), since R-D6B9J may
limit only snapshot deletion during machine sweeps.

proposed_drop: none

### Related evidence from `sandbox-keys/l2`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/build.rs:1268`

Paths relative to crates/farhelm-helm/src/tensorlake/. R-D6B9J at INTERNALS.md:908-916 includes set-aside machines in
the 15-second sweep. build.rs:1814-1832 passes the shared deadline, but retry_set_aside at 1260-1298 awaits get_sandbox
without it before starting the bounded sweep (1501-1503,1575-80). With the original key restored and a slow name lookup,
that request alone can take 30 seconds (R-1T7K3). A late question is logged only per ../environment/recipes.rs:1456-1468
and R-KF51V. Bound the new name lookup by sweep_by and check expiry before continuing. Separate retired snapshot
deletion at 1832 may be outside the machine-sweep rule and is not required for this case.

Suggested bucket: other because the recipe stays recoverable on a faster retry

Confidence: confirmed by source

possible_cover: Synthesis confirmed overlap with sandbox-build/l8 (build.rs:1164,1270,1832), which includes this
specific omission. key-storage/l6 addresses the related slow retired-snapshot path. Keep the distinction between
preserving a late offer and bounding a sweep.

proposed_drop: none

### Related evidence from `key-storage/l6`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/build.rs:1832`

In crates/farhelm-helm/src/tensorlake/build.rs:1814-1833 the 15-second deadline goes to machine cleanup but not
delete_retired. Lines 1616-1645 wait serially for each snapshot and retain all unconfirmed entries. Two 11-second
not-found responses under a different key fit the provider limit (tensorlake/INTERNALS.md R-1T7K3) but miss
sessions.rs:4091,4133's 20-second bound. environment/recipes.rs:1388-1393,1461-1465 generates the offer only after this
work, without remembering it. The next Delete repeats the same waits. Compare tensorlake/CONTRACT.md:582 R-V61JM and
CONTRACT/environments-recipes.md:759-761 R-KF51V. Preserve a completed late offer for the next request, revalidating its
entries and retrying destruction on consent. Check against the existing delayed deletion cases. Synthesis distinguishes
the existing missing timeout from the new loss of an actionable offer. The 30s timeout at
tensorlake/http.rs:25,122,341-344 predates this patch. The new behavior retains the entries after a wrong-key 404 but
loses the offer when the caller already got a 504. Applying a deadline alone can still leave no way to consent under
sustained latency.

Suggested bucket: other, repeated slow replies needed and clearing the key provides a workaround. Confidence: confirmed
source path, timing conditional.

possible_cover: sandbox-build/l8 includes the retired snapshot deadline, sandbox-keys/l2 covers a different wait.
R-KF51V allows late logging but promises the next attempt shows why.

proposed_drop: none
