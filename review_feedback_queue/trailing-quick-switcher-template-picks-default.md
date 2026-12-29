# Quick switcher template picks default to this machine beside a sandbox or container despite the ordinary New promise

Reviewed commit: df7912e754c271e4db95e41eab090198039c683d

## TLDR

Picking a template without placement for editing beside a disposable session shows this machine and potentially a local
recent folder instead of a fresh environment with the same recipe and place.

## Details

Review settings-3/l2 at df7912e754c271e4db95e41eab090198039c683d newly specifies ordinary New here. The code path
predates it. Confirmed by tracing new_draft, closing l2 as a finding.

CONTRACT/templates-quick-launch.md:276-277 and CONTRACT/desktop-chrome-and-ui.md:740-742 promise ordinary New for
section picks. CONTRACT/launcher-flow.md:97-98 and CONTRACT/environments-sandbox-sessions.md:646-648 distinguish New
from the direct Quick launch row. In crates/gui/farhelm-gui/src/, session_list/quick_switcher.rs:937 calls
templates/dispatch.rs:308-344 which takes launcher/entry.rs:211-218. Its new_draft at :677-711 excludes session-owned
hosts and has no target. Only :141-152 seeds the environment. Compare a placement-free section pick against New in the
environment fixture in launcher/entry_tests.rs, also checking that the separate Quick launch row remains local. Share
the environment-aware prefill for editing or specify an explicit exception if intended. Synthesis update: confirmed the
distinction between three switcher paths and the coverage gap. launcher/entry.rs:123-135 seeds the environment for both
New and named New. templates/rows.rs:159-166,201-211 routes Cmd+J and Quick launch to the direct dispatcher. The
templates section uses neither path. launcher/entry_tests.rs:1083-1105 compares ordinary and named New to direct_prefill
only. templates/rows_tests.rs:135-170 checks a section pick without an environment session. Combine these fixtures and
assert the resulting target, since the host behind the environment can still be local in a correct draft. R-9Y3T0
explicitly distinguishes the Quick launch row, with no exception for section picks.

Suggested bucket: other. Incorrect editable prefill, no automatic launch, user can correct before launch. Confidence:
confirmed by source only.

Possible coverage: R-NBMCM says New on its prefill, no explicit environment exception.

### Related report from codex-11/f2

Beside a sandbox, a template without a destination opens for editing on the helm’s own machine instead of a fresh
sandbox like the current one.

Review codex-11/f2 at df7912e754c271e4db95e41eab090198039c683d (contract, adjacent comparison requested).

CONTRACT/templates-quick-launch.md:276-282 limits the direct default to the Quick launch row.
CONTRACT/desktop-chrome-and-ui.md:740-742 promises ordinary New for section picks.
CONTRACT/environments-sandbox-sessions.md:646-648 and CONTRACT/launcher-flow.md:97-98 require environment preselection.
In crates/gui/farhelm-gui/src/ compare launcher/entry.rs:123-152 with templates/dispatch.rs:308-344. The latter calls
entry.rs:211-218,677-711, excluding owned hosts and skipping seed_target. Check the resulting target for identical open
sandbox and placement-free edits via both paths. Share the ordinary New seed for editing while preserving direct
shortcuts.

Suggested bucket: other, editable before launch. Confidence: confirmed by source.

Possible coverage: settings-3 l2, same issue.
