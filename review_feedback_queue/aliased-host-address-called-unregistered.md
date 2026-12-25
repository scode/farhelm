# After a host gets an alias, naming it by its address says that it is not registered

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's notes or agent instructions name a host by its SSH address. Later the user gives it an alias in the app. The
next command that uses the address answers that no such host is registered and lists the known hosts by name. The host
is registered and connected. With several aliased hosts the agent has to guess which one it is, or reports that the host
was removed.

## Details

`resolve_host` (`crates/farhelm-helm/src/agent_requests.rs:1859-1899`) compares only display names, and its message says
"no host named … is registered with this helm; known hosts: …". `farhelm agent hosts` leaves addresses out on purpose
(`crates/farhelm-proto/src/lib.rs:3243-3275`). The test `create_on_the_raw_destination_is_refused_once_aliased` pins the
refusal.

Fix: keep the refusal, and when any listed host has an alias add that such a host is known only by its alias, and to ask
the user which one is meant. Naming the matching alias would help more, but it confirms to the agent that an address is
registered, so it needs a decision against the privacy choice above.

Suggested bucket: `other`, because the user can say which host it is.

Confidence: confirmed from source.

Possible cover: R-93YW1, R-M0J81 and R-SD8RV specify that a host is named only by its display name. They do not address
the words of the refusal.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
