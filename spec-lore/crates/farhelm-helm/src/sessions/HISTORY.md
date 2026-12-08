# History: crates/farhelm-helm/src/sessions

History behind the rules of the helm's session routes. Read before changing or removing a cited rule; nothing here is a
current rule.

## Schema changes

- undated (R-6VNWV): helm schema 55 added the nullable `preferences.tunnel_consent` column; source: I0317.1

## Protocol changes

- undated (R-EF62Q): protocol 17 added `BrowseDirectory` and `DirectoryListing`, the helm-routed directory browse;
  source: I0344.7

## Decisions

- 2026-12-08 (R-4DZA6): the maintainer decided that the relay may read each input message's kind and mouse fields while
  forwarding it unchanged, settling the open question between I0301.1 (the helm relays an attachment's messages without
  reading them) and I0563.7 (the terminal path reads a frame's tag and mouse fields); source: maintainer decision
  2026-12-08
- 2026-12-08 (R-Z7VB7): decided on the maintainer's behalf that a trash delete waits the ordinary 20-second host reply
  bound and that no sixty-second deadline exists, settling the open question between I0424.5 ("the ordinary mutation
  deadline is sixty seconds") and the code, which has no such deadline; source: resolved on the maintainer's behalf
  2026-12-08, at their request, as a question needing no product judgment
