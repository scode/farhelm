# After fixing an address outside Farhelm, the user is never told to press Retry, and Adopt accepts the wrong machine

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host is listed under an SSH alias. The alias, or the address behind it, comes to lead to another of the user's
machines that also runs Farhelm. The row says that Farhelm will not connect until the user adopts the new host or fixes
the address. The user corrects the SSH config or the router. Nothing happens, because Farhelm does not check this state
again by itself, and nothing says to press Retry. The destination in Host settings is already right, so Adopt looks like
the only step left. It accepts the wrong machine without checking the address again and clears the host's settings. The
next connection reaches the right machine and reports a changed ID the other way round.

## Details

Suggested bucket: `other`. The state is uncommon. Following the only advice left loses the host's credential choices,
tunnels, permissions and session list, which can be entered again but not restored.

The state waits with no timer (`crates/farhelm-helm/src/manager.rs:5186-5210`). The remedy names Adopt or the
destination (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:713-716`), while the duplicate remedy beside it ends in
"then choose Retry". `adopt` compares the approval with the last reported ID and does not connect first
(`crates/farhelm-helm/src/manager.rs:3565-3630`). `adopt_identity` checks only that Farhelm's own destination text is
unchanged, which an outside fix does not alter, and then clears the settings
(`crates/farhelm-helm/src/store.rs:10206-10307`). `website/src/content/docs/docs/using/manage-hosts.mdx` gives the same
two choices.

Fix: add "If you fixed the address outside Farhelm, choose Retry." to the remedy and the website. Better, check the ID
again before Adopt takes effect and refuse if it changed.

Confidence: confirmed from source. If SSH notices a changed host key first, the user sees a connection error instead; an
alias moved between two machines whose keys SSH already knows gets here.

Possible cover: R-NEN0F asks whether to adopt or fix the destination and R-Y54PP specifies the waiting. Neither accepts
leaving Retry out. R-3XSY1 protects against adopting an ID the user was not shown, not against one that is no longer
there. Adopt's missing question is a separate item from the same review.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
