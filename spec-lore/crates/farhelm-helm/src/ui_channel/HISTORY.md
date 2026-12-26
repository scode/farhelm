# History: crates/farhelm-helm/src/ui_channel

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-11-15 (R-QFYPG, R-RZ0MY): the maintainer decided that the app is single-UI, so every terminal attach displaces
  and code adds no handling for several UIs or several viewers of one session; the product's one-UI seat is dated
  2026-11-12 under "One GUI at a time", and helm-client code comments attribute the 2026-11-15 decisions to the
  migration's orchestrator, so these may be two separate decisions; source: I0075.1, I0075.3.
- 2026-12-08 (R-898GY): decided that the terminal text size is a second value the GUI holds ahead of the store, beside
  the sidebar width, settling the open question between I0054.2 and I0085.3, I0085.4; source: resolved on the
  maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-13 (R-EJKGK): stated in R-EJKGK that each accepted `PUT /ui/session-query` replaces the channel's whole query,
  omitted fields resetting, while a refused one keeps the prior query. The channel already behaved so and the GUI's
  filters relied on it, citing R-EJKGK, but no rule said it. The detail names no cap field among those that reset, since
  the query has none (the listing cap is fixed); source: the maintainer's 2026-12-12 triage decision on
  `trailing-citation-rewrite-misattributions.md`, carried by the `docs-and-comment-cleanup` plan.
- 2026-12-13 (R-HEVXV): R-HEVXV no longer says a command sets the session list's cap. The query has filter, sort and
  selected-session fields and never had a cap field; the cap is the fixed listing cap, which the GUI cannot change
  (R-39S32), so the rule now says so in its summary and detail. Found by the spec review of the
  `docs-and-comment-cleanup` plan, after R-EJKGK's detail had dropped the same wrong cap field; source: the code,
  correcting the rule's wording with no change in behavior.
- 2026-12-24 (R-898GY): the maintainer decided that a control may show its own pending choice until the save's reply,
  and that an unsaved choice never applies outside that control. R-51HMW holds the exceptions, and its history says why;
  source: triage outcome `unsaved-setting-rules-disagree.md`.
- 2026-12-26 (R-898GY): the rule covers in-flight writes along with pending choices. The history of R-51HMW records why
  the maintainer made an exception to the 2026-12-24 decision for the open session's automatic read mark.

## Rejected designs

- undated (R-4J40Y, R-GR6H6, R-ZXD2P, R-CTQCG): the GUI reading the open session with `GET /api/sessions/{id}` was
  rejected: it would be pushed state fetched (stale between reads), and it waits on the host without a bound; carrying
  the open session in the session collection replaced it; source: I0058.5.

## Earlier behavior

- undated (R-TBQ1Z): the previous client reread the shared preferences before an automatic pick; the pushed preferences
  superseded that reread; source: I0056.3.
- undated (R-7RSVJ): the data that stays a re-issued query rather than a pushed collection was defined as the data the
  previous GUI polled; source: I0056.7.
