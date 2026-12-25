# An agent cannot clone a suspended sandbox session, though the app can

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user suspended a sandbox session yesterday and asks an agent to make a copy of it. The copy would be a new sandbox, so
the old one should not have to run. The request is refused because the host "is suspended" and "runs again once it is
resumed". The agent has no command to resume it, and is not told that Clone in the app works.

## Details

`clone_environment_for_agent` (`crates/farhelm-helm/src/agent_requests.rs:4689-4790`) connects to the source's sandbox
to read its launch live. Its comment says that a suspended source "is therefore refused until it is resumed", because
the helm's cache can describe a launch the session no longer has. In the app, "Clone and Delete stay available" while
suspended (R-HE14H).

Fix, keeping the live read: "this session's sandbox is suspended; ask the user to resume it, or to use Clone in
Farhelm". The host's number in the present message is `offline-host-refusal-names-number.md`.

Suggested bucket: `other`, because the app offers a way round.

Confidence: confirmed from source.

Possible cover: R-8W6MT (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`) requires the live read and gives the
stale cache as its reason. It does not mention a suspended source or the missing advice.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
