# Settings and the website describe ntfy alerts as carrying only titles and host names

Reviewed commit: 721dd96fe7315659b661faa0ede8656d5f4192a1

## TLDR

A user reading what Farhelm sends to their ntfy server is told, in Settings and on the website, that an alert carries
only the session's title and host. With the Agent is blocked switch on, a blocked alert also carries whatever reason the
agent wrote (up to 500 characters of agent-composed text, which can name files, commands, error output or anything else
the agent saw), so a user choosing a public ntfy.sh topic is told less than is sent.

## Details

Narrowed: the spec side of this item is settled. The maintainer decided that blocked alerts keep carrying the agent's
reason and that every disclosure says so. R-TJ3KT (`CONTRACT/security.md`) states that and lists the three disclosures
below as its known gap; R-0880Z, R-B9WN9 and R-7GGBZ already name blocked alerts. What remains is wording only, no
behavior change:

- The Notifications section of Settings: `INTRO` in `crates/gui/farhelm-gui/src/settings/ntfy.rs` ("Send a session's
  title and host when it waits for you").
- The website's security page: `website/src/content/docs/docs/how-it-works/security-model.md`, the ntfy sentence ("your
  helm sends a waiting session's name and its host's name to the ntfy server you chose").
- The website's session-list page: `website/src/content/docs/docs/using/session-list.mdx`, "ntfy alerts" ("An alert
  contains the session's title and host, so avoid sensitive text in titles").

Fix: have each say that a blocked alert also carries the reason the agent wrote, which Farhelm does not filter. The
reason's path, for verification: `AlertKind::Blocked` in `crates/farhelm-helm/src/ntfy.rs` builds "<title> on <host> is
blocked: <reason>", queued from `crates/farhelm-helm/src/agent_requests.rs`, which only cleans presentation-unsafe
characters and refuses a reason above 500 characters. Then remove R-TJ3KT's known gap.

### Triage notes

- Recorded bucket: `other`.
- Suggested bucket (reviewer): other (documentation/disclosure drift; no code defect, but it is a privacy disclosure the
  user relies on when choosing a public ntfy.sh topic).
- Confidence: confirmed.
- possible_cover: none known
- proposed_drop: none

### Provenance

Trailing code review of `dbb153ec94149a598a747af8ab306a3df0514641..b2d540a8dacfb94140e5eb0927d78e447ce46111` (run
`ef8bcf48-a7d4-4d80-9e04-457b0ff30acc`), Claude Code `claude-opus-5-5` at high effort under persistent-review.

- g19/f1 (finding), group g19 "ntfy waiting alerts: helm delivery", findings log line 1.
