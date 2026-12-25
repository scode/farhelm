# When Tensorlake is short of capacity, Farhelm does not say that it is waiting for that

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user launches a session in a new sandbox while Tensorlake is short of capacity. The step reads 'Creating a sandbox…'
for up to ten minutes and looks hung. If it fails, they read 'Tensorlake did not start the sandbox within 15 minutes',
or a bare code such as 'no_capacity'. A snapshot build waits up to 25 minutes in the same way. The preparation before a
launch says only that Tensorlake 'ended the preparation sandbox'. Farhelm has the reason in most of these cases and does
not show it.

## Details

The create call may hold for ten minutes and nothing explains the wait
(`crates/farhelm-helm/src/tensorlake/hosts.rs:520`; `CREATE_TIMEOUT` in
`crates/farhelm-helm/src/tensorlake/http.rs:30`). While a host's sandbox is pending, the raw reason is shown
(`hosts.rs:562`), but the timeout message at `:565` leaves it out. For a sandbox that ended, the code wins over
Tensorlake's fuller explanation (`:553`, and `crates/farhelm-helm/src/tensorlake/build.rs:1070`).

During a snapshot build the pending reason is read on every poll and used only in the timeout message
(`build.rs:1063-1100`), because the progress carries only a step and a start time. The preparation drops both the
pending reason and the reason for ending (`build.rs:1838` and about `:1850`).

To verify, compare those three waits. A fix says during the create that Tensorlake may need several minutes when it is
busy, puts the known codes into words, shows Tensorlake's explanation as well, and uses one shared text for all three
waits.

Confidence: confirmed from source. How often Tensorlake runs short, and whether it sends both reasons together, was not
observed.

Suggested bucket: `other`. The wait ends with a result, but it looks like a hang and leaves the user nothing to decide
on.

Possible cover: R-1927H specifies the step's name only, and R-B0VDK the limits. Neither mentions the reason.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
