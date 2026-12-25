# A wrapper prefix remembered from one host is filled in on hosts that do not have it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts Claude on their workstation with a wrapper prefix, a script that exists only there. Next time they choose
Claude on a different host, Farhelm fills in the same prefix. If More options is folded, only a small label shows it.
The session fails on that host because the script does not exist there. The user clears the prefix and launches, and
with that Farhelm also forgets it for the workstation. Someone who alternates between the two hosts has to correct the
field each time.

## Details

Bucket: `other`. The failure is visible and the field can be corrected, but it comes back.

The helm keeps one remembered prefix per agent type, for all hosts (`crates/farhelm-helm/src/store.rs:266-309`), and a
launch without a prefix removes it. The launcher loads it when an agent is chosen
(`crates/gui/farhelm-gui/src/launcher/draft.rs:907-910` and `launcher/view/choices.rs:107-130`). Choosing another host
(`draft.rs:1148-1173`) does not change it.

There is a quieter case. If a program of the same name exists on both hosts and does something different, such as
setting other credentials, the launch succeeds with the wrong setup.

Verify: in a store test, record a launch with a prefix on one host and read what a new draft for another host gets.

Fix: remember the prefix per agent and host. For a host with no memory of its own, leave the field empty, or fill it in
with a visible note about which host it came from.

Possible cover: R-XTM9M says that the memory is helm-wide per agent type and that a launch without a prefix clears only
that agent's memory. R-KQFHG describes loading it on an agent switch. Neither gives a reason for sharing it between
hosts or accepts the failed launches. The docs page `website/src/content/docs/docs/agents/agent-wrappers.md:26` says
"for each agent" and does not mention hosts.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
