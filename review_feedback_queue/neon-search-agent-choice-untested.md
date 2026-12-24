# No search test covers `neon` choosing Antigravity (TUI) rather than Antigravity (Farhelm)

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that typing `neon` in the launcher picks the ordinary terminal agent and not the experimental one. The
code does this today, but nothing in the search tests would notice if that broke.

## Details

Bucket: `other`. Test gap only; the shipped behavior is correct by reading.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-search-1/f3`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/launcher/search_tests.rs:167`

R-5N5HH (CONTRACT/launcher-composer.md) ends with 'with no agent chosen, `neon` preselects Antigravity (TUI)'s model,
never Antigravity (Farhelm)'s' and lists three enforcing tests in search_tests.rs (167-230, plus the grok and
registered-ID tests). None uses a borrowed catalog: the only `neon` in the file is a hand-built Row at line 1535 for the
badge test. The behavior comes from `harness.unwrap_or(model.harness)` in
crates/gui/farhelm-gui/src/launcher/search.rs:738-742. The equivalent check exists only for the model field
(model_tests.rs:266-275), which uses other code. In search_view_tests.rs the borrowed catalog tests (2605 onward) start
with Antigravity (Farhelm) already chosen.

How to verify: grep `neon` in search_tests.rs.

Fix: add a catalog row owned by Antigravity with family `neon`, assert one Antigravity row preselected with no agent,
and an Antigravity (Farhelm) row when that agent is chosen.

Confidence: confirmed for search_tests.rs; search_view_tests.rs was checked by grep and test names, not read in full.

Possible cover: none
