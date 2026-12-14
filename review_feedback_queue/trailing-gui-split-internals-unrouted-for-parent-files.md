# Spec manifests: moving INTERNALS rules into launcher/* and settings/* children unrouted them from parent/sibling files

Reviewed commit: 9341d19e04200aec635069311525e008c6272875

## TLDR

No runtime bug, but moving `INTERNALS.md` rules into split `launcher/*` and `settings/*` child modules disconnected them
from `scripts/spec-for` when editing parent or sibling files that still implement those rules.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Moving INTERNALS rules into launcher/* and settings/* child modules made them unrouted when editing the parent and sibling files that implement them

Reviewer record `spec-mod-gui/l2` (finding, log line 9); location:
`crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md:1`.

Closing lead l2 after verifying every moved rule's implementing files and `scripts/spec-for` routing output. Reviewed
commit: 9341d19e04200aec635069311525e008c6272875 Suggested bucket: other (spec-routing defect in maintainer review
tooling; no shipped code is broken) Confidence: confirmed proposed_drop: none possible_cover: none Caveats:
`scripts/spec-for` routes ancestor `INTERNALS.md` downward to children, and routes child `CONTRACT.md` to dependents via
`depends`, but never routes a child's `INTERNALS.md` upward to its parent or sideways to siblings (verified by running
`spec-for` on `launcher/draft.rs`, `launcher/view/more_options.rs`, `launcher/view/checkout.rs`,
`launcher/view/choices.rs`, `launcher/search.rs`, `settings/editing.rs`, `settings/credentials.rs`, and
`settings/recipes.rs`). TLDR: Splitting `launcher/INTERNALS.md` and `settings/INTERNALS.md` moved multiple rules into
child `INTERNALS.md` files even though the code implementing them remains owned by the parent or a sibling module.
Future edits to those implementation files will not route their governing rules. Details: In commit
`9341d19e04200aec635069311525e008c6272875`, the following rules were moved into child `INTERNALS.md` files where their
implementing code cannot see them:

1. `crates/gui/farhelm-gui/src/launcher/search/INTERNALS.md`: `R-NTGC2` (Command tab's declared agent type offers only
   `LaunchHarness::declarable_by_command`) is implemented in `launcher/view.rs:2386-2483` and tested in
   `launcher/view_tests.rs:3936`, both owned by parent `launcher`, NOT `launcher/search`. Similarly `R-84YN8` (launcher
   footer notices and Launch accessible name) is tested in `launcher/view_tests.rs` (parent `launcher`) and
   `launcher/sandbox_view_tests.rs` (`launcher/launch`), neither of which routes `launcher/search/INTERNALS.md`.
2. `crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md`: `R-AVXBQ` (Restart with for a directly integrated agent)
   is implemented in `launcher/draft.rs:110-142` (`RestartBaseline::of`), `launcher/entry.rs:375`
   (`restart_with_reason`), and `launcher/view/more_options.rs`, all owned by parent `launcher`. `R-SK9D8` explicitly
   names `Launcher::submit_or_wait_for_preview` in `launcher/view/checkout.rs` (and called in
   `launcher/view.rs:429,3436`), owned by parent `launcher`. `R-TBNWK`, `R-T7TEN`, and `R-T0FGA` (permission escalation
   check logic) are implemented in `launcher/draft.rs:888,1075,1610` and `launcher/view.rs:569,709,1179`, owned by
   parent `launcher`.
3. `crates/gui/farhelm-gui/src/launcher/model/INTERNALS.md`: `R-KT8B8` (older catalog models in composer search,
   enforced by `launcher/search_tests.rs:277`) is implemented across `launcher/search.rs` (owned by `launcher/search`),
   which does not route `launcher/model/INTERNALS.md`.
4. `crates/gui/farhelm-gui/src/settings/tensorlake/INTERNALS.md`: `R-6Z0H7` (Settings owns one `TensorlakeAccount` above
   Credentials and Tensorlake) and `R-PWD01` (clearing/replacing the key from either Tensorlake or Credentials empties
   the leftover-sandbox list) govern `settings.rs` (parent `settings`), `settings/credentials.rs:61,301,372,658`
   (`settings/credentials`), and `settings/recipes.rs:93` (`settings/recipes`), none of which route
   `settings/tensorlake/INTERNALS.md`.
5. `crates/gui/farhelm-gui/src/settings/ntfy/INTERNALS.md` (`R-82HQS`) and
   `crates/gui/farhelm-gui/src/settings/credentials/INTERNALS.md` (`R-0SXH8`): both specify what
   `SettingsDialog::close_busy` in `settings/editing.rs:880` (owned by parent `settings`) must wait for when closing
   Settings, alongside `R-4ZHP5`/`R-1VRAE` which stayed in `settings/INTERNALS.md`; editing `settings/editing.rs` routes
   neither `settings/ntfy/INTERNALS.md` nor `settings/credentials/INTERNALS.md`.
6. Also, `crates/gui/farhelm-gui/src/launcher/INTERNALS.md:3` still opens with "Rules for changing the launcher itself:
   its questions, the permission escalation notice, recent setups..." even though those sections were moved out.
   Verification: Run
   `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/launcher/draft.rs crates/gui/farhelm-gui/src/launcher/view/more_options.rs crates/gui/farhelm-gui/src/launcher/view/checkout.rs crates/gui/farhelm-gui/src/launcher/view.rs crates/gui/farhelm-gui/src/settings/editing.rs`
   and observe that none of the child `INTERNALS.md` files are routed. Fix: Keep rules implemented by parent-owned files
   (`R-NTGC2`, `R-84YN8`, `R-AVXBQ`, `R-SK9D8`, `R-TBNWK`/`R-T7TEN`/`R-T0FGA`, `R-82HQS`, `R-0SXH8`) in the parent
   `INTERNALS.md` (which automatically routes to both parent and all child modules), promote cross-sibling contracts
   (`R-6Z0H7`, `R-PWD01`, `R-KT8B8`) to parent `INTERNALS.md` or the owning child's `CONTRACT.md` with matching
   `depends` edges, and update the stale intro line in `launcher/INTERNALS.md:3`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-gui/l2` (finding), group `spec-mod-gui`, findings log line 9
