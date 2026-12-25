# A whole sandbox or container Delete that fails after 20 seconds can leave its reason only in the log

Reviewed commit: 5fb7c4acd1cc918b52ef17057b21a7127ee8b30c

## TLDR

The user deletes a session together with its sandbox or container, and it takes longer than 20 seconds. Farhelm stops
waiting and says the hosts list will show the result. If the deletion then fails early, the hosts list shows nothing
special: the sandbox is still there and looks normal, and the reason is only in Farhelm's log. The rules accept this
today.

## Details

Bucket: `high`. Same class as `late-delete-replace-failure-only-logged.md`: the user is told to expect a result and
never gets one, and may believe a sandbox is gone that isn't. `other` is defensible, because nothing is lost, the
sandbox stays listed, and a second Delete that fails within the 20 seconds shows its reason. Whether a sandbox left this
way keeps costing money was not checked.

Found while planning the triage outcomes at `5fb7c4acd1cc918b52ef17057b21a7127ee8b30c` and recorded at the maintainer's
request on 2026-12-24, knowing that the rules accept it. Source and contract reading only; nothing was executed.

Coverage check when recorded: accepted by rule. R-AJ1SR (`CONTRACT/environments-sandbox-sessions.md`) says: "Accepted
gap: any other sandbox stays listed in its ordinary state, with the reason only in the helm's log, as for a host
removal." R-3575J (`crates/farhelm-helm/src/environment/CONTRACT.md`) says the same for the helm, and R-19PR4 and
R-HH78C (`CONTRACT/environments-containers.md`) cover containers. The plan `deletes-finish-or-say-why` puts late
failures of a single session's Delete in the notices bell and leaves whole-environment Deletes to R-3575J.
`bulk-actions-cover-what-you-see` lists the same thing as a known limit for marked sessions. No plan changes it.

Location: `crates/farhelm-helm/src/sessions.rs:4059`

`delete_session` with `delete_sandbox` runs `delete_whole_environment` (`sessions/sandbox.rs:511`) under the 20-second
`HOST_REPLY_BOUND`. Past the bound, `await_host_reply` (`sessions.rs:4021`) answers 504 and hands the rest to
`log_late_failure`, which only writes a warning. The text the user gets (`whole_environment_delete_carries_on`,
`sessions/sandbox.rs:494`) says "the deletion carries on, and the hosts list will show the result".

That is true once the environment is sealed, meaning Farhelm has recorded that it is being destroyed: a failure is then
kept and Hosts shows it with Retry. `remove_registered_host_locked` (`hosts.rs:1636`) takes the other branch for an
unsealed environment, and a failure there leaves the host in its ordinary state. The comment above
`whole_environment_delete_carries_on` says so.

The app treats this 504 as routine rather than as a failure
(`crates/gui/farhelm-gui/src/session_list/environment.rs:113`) and drops the Delete's record, so no line stays on the
row either. The module comment in `environment_delete.rs` says "a whole-lane failure after the bound reaches only the
helm's log". R-AJ1SR's "as for a host removal" suggests that removing a host from Hosts has the same gap; I did not
trace that route.

Verify: a helm test that holds an unsealed environment's removal past the bound, then fails it, and looks at the host's
state and the notices.

Fix: post the late failure in the notices bell by the route `deletes-finish-or-say-why` adds for a session's Delete, and
change R-AJ1SR, R-3575J, R-19PR4 and R-HH78C to match. If the gap stays accepted, at least stop promising in the timeout
text that the hosts list will show the result.

Confidence: confirmed from source; not executed.

Possible cover: R-AJ1SR, R-3575J, R-19PR4 and R-HH78C, as above. Fixing this means changing an accepted gap.
