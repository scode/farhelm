# Trailing code review checkpoint

Last reviewed commit: `2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through 2fd8c363

The review covers `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282`. Of 33 commits (0
merge commits), 9 touched product code, tests, executable maintainer tooling, or the module spec tree (`#5835`, `#5836`,
`#5839`, `#5843`, `#5855`, `#5857`, `#5858`, `#5860`, `#5862`). The other 24 touched only excluded material. The
inventory classifies all 313 per-commit paths. The 227 in scope (153 product code and tests, 72 spec tree, 2 maintainer
tooling; 9 binary `.blob` checkpoint fixture patches) are preserved as per-commit patches (25,612 raw diff lines /
1,257,860 bytes; 25,623 lines / 1,259,156 bytes with commit headers). The 86 excluded paths are plans and reports (46),
review bookkeeping (12), release prose (8), history (7), TODO records (7), agent instructions (3), efforts metadata (2),
and ordinary documentation (1).

All 25,623 mandatory patch lines (1,259,156 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets, and zero unfinished calls. Two groups reported harmless `unrecognized` audit records
(`step_update:error_message` on `voice-prefs-and-capture` and `step_update:checkpoint` on `voice-controls-and-settings`)
that carried no missed reads. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high effort. All 24 turns
completed across 7 functional groups. Every group synthesized on turn 2 with cross-group inputs where interfaces existed
(reconciling CoreAudio UID validation, `voice_preamble` helm validation, macOS modifier dedup across blur/focus,
`HostText` BiDi isolation across `controller.rs` and `overlay.rs`, `Intent::Send` async drain vs `VoiceGuard` snapshot
and `/clear` handling, `DirectAgentView::clock` 1-second vs 30-second lending to `voice::overlay::indicator`, ACP timing
edge payloads, and Guarded mode config options), then ran discovery after its interface neighbors completed synthesis.
`voice-prefs-and-capture` (`f2`) and `antigravity-acp-mode-config` (`f3`) each found 1 new verified finding on their
first discovery pass and returned an explicit empty discovery pass on turn 4; `voice-controls-and-settings` reopened on
turn 4 after receiving `voice-prefs-and-capture/f2` as cross-group input and returned an explicit empty discovery pass;
the remaining four groups returned an explicit empty discovery pass on turn 3. The search counts list newly verified
findings per discovery pass. No open leads, unread ranges, or pending cross-group inputs remained, and the run ended
quiescent. These are source and contract checks only.

| Group                                                                                                                         | Patch lines | `agy` session                        | Turns | New per search |
| ----------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| voice-prefs-and-capture — Voice prefs, proto, store/config bundle, installer, macOS capture & GPUI patches (#5835, #5836)     |        4279 | 4dd6718d-b75d-49f6-9493-ce2eb52dd9e9 |     4 | 1, 0           |
| voice-controller-and-wire — Voice contracts, wire/helm/client path, and GUI voice controller/actions/focus (#5839 part 1)     |        2987 | 6a92d938-8a12-4829-a97f-517c786d2d91 |     3 | 0              |
| voice-delivery-and-panes — Voice delivery into session pane, terminals, and direct-agent views (#5839 part 2)                 |        2547 | c2b35a04-03f9-423c-b6e4-dd07ce6cc5c4 |     3 | 0              |
| voice-controls-and-settings — Voice UI controls, Settings Voice page, overlay, shortcuts, goldens (#5843) & menu test (#5862) |        4005 | 703ca8e1-889f-4c44-b49e-656f16924404 |     4 | 0, 0           |
| direct-agent-timing-backend — Direct-agent live work timing in proto, supervisor runtime/ACP/transcript/checkpoints (#5855)   |        4259 | 115a2eaf-27a2-4949-a788-3bfd74ac951b |     3 | 0              |
| direct-agent-timing-gui — Direct-agent GUI reply ages, elapsed work tracking, display & ticker (#5855 GUI, #5857, #5858)      |        3555 | 41cf8b8e-363e-41ba-9f1c-c2be7ea1f671 |     3 | 0              |
| antigravity-acp-mode-config — Confirm Antigravity permission modes through ACP config options (#5860)                         |        3991 | 26279a90-5066-4725-abe2-2b9a71847bee |     4 | 1, 0           |

Reviewers logged 20 active findings and 48 set-aside candidates (zero withdrawn, zero open leads). Consolidation yielded
19 verified finding groups (deduplicating `voice-controller-and-wire/f2` and `voice-controls-and-settings/f1`), 0
unverified-after-investigation groups, and 48 excluded candidate groups, with zero undispositioned, stale, or
conflicting records.

The independent drop-check register (`register.json`) had 0 entries: zero findings were withdrawn, zero carried
`proposed_drop`, zero were lowered out of `highest`, zero were proposed for dropping during coverage or filter checks,
and zero set-aside spec-accepted candidates could belong in `highest`.

The queue extends 1 existing item (`trailing-config-update-clears-deferred-effort-unknown.md`, `other`) and adds 18 new
items (1 `highest`, 3 `high`, 14 `other`), with 4 borderline items recorded in their higher bucket for unattended
bucket-uncertainty surfacing (`trailing-terminal-voice-guard-after-drain.md` in `highest`, borderline `highest`/`high`;
`trailing-macos-modifier-dedup-drops-post-focus-press.md` and `trailing-lone-modifier-chord-leaves-voice-error-pill.md`
in `high`, borderline `high`/`other`; and `trailing-voice-overlay-readiness-missing-aria-live.md` elevated from the
reviewer's `other` to `high`, borderline `high`/`other`).

Private run `69d3f120-286b-4b3f-a916-8cfe1abd748b` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `findings-summary.json`, `consolidated.json`,
`consolidated.md`, `register.json`, `register-verdicts.json`, and `metrics-summary.json`. Each group directory holds
`source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`, `progress.md`, `conversation_id`, and the turn prompts,
streams, replies, and `turnN.audit.json` reports (the final turn is the final audit and empty discovery pass for each
group). Cumulative primary reviewer usage across the 7 sessions (latest `result.usage` per session) was 3,814,905
uncached input tokens, 170,032,894 cache-read tokens, and 791,548 output tokens (527,953 thinking).
