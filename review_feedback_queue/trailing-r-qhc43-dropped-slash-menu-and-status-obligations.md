# Spec text: tightening R-QHC43 dropped slash-menu, Esc, status-line, and /clear discard obligations

Reviewed commit: 26f15b72e18f8c6c420a73599f9c97acb5a7d223

## TLDR

No runtime bug, but tightening `R-QHC43` in `CONTRACT/direct-agents.md` dropped several slash-menu, Escape, status-line,
and `/clear` obligations that did not exist in its detail section.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Tightening R-QHC43 in CONTRACT/direct-agents.md dropped slash-menu navigation, Esc behavior, status-line model/effort display, and unconfirmed /clear discard without moving them to detail

Reviewer record `spec-mod-gui/f2` (finding, log line 6); location: `CONTRACT/direct-agents.md:44`.

Reviewed commit: 26f15b72e18f8c6c420a73599f9c97acb5a7d223 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none Caveats: Existing tests listed under `R-QHC43`
(`escape_closes_the_menu_and_keeps_the_draft_and_the_turn`,
`the_arrows_move_the_menus_highlight_and_enter_or_a_click_runs_it`,
`the_status_line_shows_the_model_and_effort_beside_the_mode`) still pass; the defect is a spec-edit loss in the
authoritative product contract. TLDR: The product spec for the directly integrated agent slash-command menu (`R-QHC43`)
lost its requirements for keyboard navigation (`Up`/`Down`/`Tab`/`Enter`/`Esc`), that `Esc` closes the menu without
clearing the draft or cancelling a turn, that `/clear` discards waiting prompts without confirmation, and that the
status line shows the active model and effort alongside the mode — breaking a cross-reference from
`CONTRACT/session-status-row.md` (`R-X68AF`). Details: In commit `26f15b72e18f8c6c420a73599f9c97acb5a7d223`,
`CONTRACT/direct-agents.md:44-47` shortened `R-QHC43`'s summary and appended
`(navigation, /model//effort, and recovery in detail)` without editing `### R-QHC43: The slash-command menu`
(`CONTRACT/direct-agents.md:262-289`). Checking `### R-QHC43` confirms that four obligations removed from the summary do
not appear anywhere in `### R-QHC43`:

1. Keyboard navigation (`navigable by Up/Down, Tab, Enter and Esc`) and the Esc guarantee
   (`Esc closes the menu without clearing the draft or cancelling a turn`), even though the new summary explicitly
   claims `navigation ... in detail`.
2. Status-line display (`the status line shows the active model and effort alongside the mode when advertised`).
   Moreover, `CONTRACT/session-status-row.md:336-337` (`R-X68AF`) explicitly cites `R-QHC43` as the authority for this
   (`the live model and effort are in the session's status line under the prompt editor (R-QHC43)`), leaving that
   citation pointing to a rule that no longer states it.
3. That `/clear` discards waiting prompts `without confirmation` (line 266 only says
   `The menu warns about discarded prompts`).
4. Also in `CONTRACT/direct-agents.md:18-20` (`R-X7A0R`), the shortened summary points to `(exact places in detail)`
   after dropping the specific open-session locations
   (`the Agent tab's exp chip, a dim first-line notice, and · exp on the status line`), which `### R-X7A0R`
   (`CONTRACT/direct-agents.md:59-75`) does not name either. Verification: Compare
   `CONTRACT/direct-agents.md:18-20,44-47` and `59-75,262-289` against commit
   `26f15b72e18f8c6c420a73599f9c97acb5a7d223~1`. Fix: Move the removed obligations into
   `### R-QHC43: The slash-command menu` (menu keyboard navigation and Esc behavior, status line showing active model
   and effort alongside mode when advertised, and `/clear` discarding waiting prompts without confirmation) and into
   `### R-X7A0R: Experimental marking` (the exact open-session marking locations: Agent tab `exp` chip, dim first-line
   notice, and `· exp` on the status line, plus the launcher warning callout below the agent chips).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-gui/f2` (finding), group `spec-mod-gui`, findings log line 6
