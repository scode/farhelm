# Spec text: R-GFACF limits the refresh of reported conversations to Goose and Pi

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

Nothing goes wrong for the user today. The rule says that the supervisor's regular check of which conversation a session
can resume covers Goose and Pi only, while the code covers every agent that reports its conversation through a hook. A
later change that follows the rule could leave the session list with an outdated Resume offer for Claude, Codex and the
others.

## Details

Bucket: `other`. Spec text only; the code is right.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered. No queue file, triage outcome, plan, TODO.md entry or BUGS.md entry mentions
the rule. The plan `tests-supervisor-store`, whose planning turned this up, edits no rule file.

Location: `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md:156` (summary) and `:750` (detail)

The summary says that each capture pass "reconciles the report-only kinds with their durable row". The detail says: "The
report-only kinds here are Goose and Pi." `refresh_report_only_captures`
(`crates/farhelm-supervisor/src/service/capture.rs:298`) skips only kinds without an integration, so it visits Claude,
Codex, OMP, Grok, Antigravity, Muse and custom agents too. Its comment gives the reason: "a hand-written list silently
skipped any kind added later, leaving its reported identity unmirrored."

Among those sessions it refreshes only the ones whose stored conversation came from a hook (`conversation_source` is
`hook`). An agent that Farhelm talks to directly is integrated as well, but its conversation is stored with the source
`protocol` and is passed over (the comment on `DirectAgentIntegration` in `agent_kind/mod.rs`).

The next rule on the same subject, R-SV9JJ (`service/capture/INTERNALS.md`), names no kinds and needs no change.

Verify: compare the rule with the loop in `refresh_report_only_captures` and with `integration_for`
(`agent_kind/mod.rs:1238`).

Fix: name the condition instead of the agents. Possible texts:

- Summary: "Each capture pass reconciles every integrated kind's hook-reported conversation with its durable row before
  serving an offer, without opening vendor files, and updates the mirror only if unchanged."
- Start of the detail, in place of its first sentence: "This covers every kind with a conversation integration, not a
  list of kinds. A conversation stored from another source, such as a direct agent's protocol, is left alone."

The heading "Capture passes reconcile report-only kinds" and the rule's place under "Goose and Pi" should follow.
`enforced_by` names one Pi test, which stays valid. This records what the code already does, so it changes no decision.

Confidence: confirmed from source. The harm is a risk for later changes and has not happened.

Possible cover: none found.
