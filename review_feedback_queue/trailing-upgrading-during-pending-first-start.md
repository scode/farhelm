# Upgrading during a pending first start on a resumed Codex chat hides valid usage for the whole turn

Reviewed commit: fe59296025cdd02aea41d950d072f02d6588104d

## TLDR

After a supervisor upgrade the first turn in a resumed chat can show no context meter even after Codex confirms the
user's prompt and supplies fresh counts.

## Details

Review codex-16/l5 at fe59296025cdd02aea41d950d072f02d6588104d

Under crates/farhelm-supervisor/src/direct_agent/, trace a format 12 named resume with known settings, no early goal, no
gap or switch and the first ordinary turn/start checkpointed before its reply. The old writer (fe5929602^,
codex/open.rs:196-204 and codex/input.rs:449-475,502-526,539-546, same behavior at range end open.rs:196-207) opens an
early goal before releasing any local start. A first numbered turn with a pending non-steer start therefore cannot be
such a goal. codex/input.rs:260-264 distinguishes that submission. Yet codex.rs:1364-1376 marks it as a possible early
goal and codex/settings.rs:500-517 blocks usage. Replay of acceptance (codex/input.rs:608-652) does not call
settings.start again. Even fresh matching usage after acceptance fails codex.rs:865-870 until another start or reroute.
R-AE47K and R-GB1W8 require withholding only when model evidence is missing. Exclude input.starting() from the
resumed-goal heuristic while preserving separate gap checks. Contrast runtime/tests/codex.rs:957-969, which starts from
an already answered submission where a recorded prompt could indeed be a steer.

Suggested bucket: other, limited to a display omission across a legacy upgrade boundary. Confidence: confirmed by static
source, no runtime observation.

Possible coverage: none

Possible overlap with review_feedback_queue/FILTER.md — Upgrades from older releases combined with another rare
condition. The upgrade carries an older checkpoint across the narrow first-start interval before its reply. Only that
turn loses its meter. The upgrade filter requires a prior release. An older checkpoint writer is identified, but its
release status is not established here.
