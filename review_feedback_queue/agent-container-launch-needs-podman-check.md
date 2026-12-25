# After Farhelm restarts, agents cannot start container sessions until the user opens New or Settings

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user restarts Farhelm and asks an agent to start a session in a container that worked yesterday. It is refused because
"this host needs a Podman check". No agent command runs such a check, and the message does not say how one is run. Each
retry gives the same answer. It works once the user happens to open New session or the container settings, because those
start the check. An old failed result has the same effect: after the user has repaired Podman, the agent is still
refused.

## Details

`launch_environment_for_agent` (`crates/farhelm-helm/src/agent_requests.rs:4806-4841`) asks the provider for its places
and refuses with the place's reason before the card. For Podman that is `cached_places` with the admission audience,
which supplies this sentence when there is no result (`crates/farhelm-helm/src/environment/podman.rs:264-290`) and only
reads the cache. Results live in memory. The checks are started from the app's own surfaces and by reconnects, rebuilds
and preparation of existing containers, so the case is a host without a live container session. The launch task would
refresh the result itself (`podman.rs:1379`), but this refusal comes first.

Fix: when a place has no result or a failed one, run the check, which is already bounded, before deciding. At the least,
say to open New session or to refresh the host in Settings.

Suggested bucket: `other`, because opening New clears it and nothing is lost. It is close to `high`, since an ordinary
request fails on a working setup.

Confidence: confirmed from source.

Possible cover: R-CNTV1 says that opening the launcher refreshes the check, and R-TQM8X
(`crates/farhelm-helm/src/agent_requests/CONTRACT.md`) that the helm checks "the place's cached availability" before the
card. Neither accepts refusing because no check has run.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
