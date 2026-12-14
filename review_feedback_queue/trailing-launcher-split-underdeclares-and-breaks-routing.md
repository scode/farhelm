# Spec manifests: splitting launcher/ under-declared children and broke caller contract routing

Reviewed commit: 9341d19e04200aec635069311525e008c6272875

## TLDR

No runtime bug, but splitting `launcher/` into child spec modules left `launcher/launch` and `launcher/search`
under-declared and broke contract routing for callers that depend only on the now-empty parent `launcher/CONTRACT.md`.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Splitting launcher/ into child spec modules left launcher/launch and launcher/search under-declared and broke launcher contract routing for templates, hosts, session_list, and session_pane

Reviewer record `spec-mod-gui/l1` (finding, log line 8); location:
`crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md:1`.

Closing lead l1 after verifying `scripts/spec-for` routing and source imports across `launcher/*` and all callers.
Reviewed commit: 9341d19e04200aec635069311525e008c6272875 Suggested bucket: other (no shipped code is broken and the
immediate harm is confined to maintainer spec-routing coverage during future reviews; note that omitted `security`,
`session-identity`, and `helm-connection` edges mean future reviews of `launcher/launch` or caller edits will not
automatically route those security/consent contracts) Confidence: confirmed proposed_drop: none possible_cover: none
Caveats: `scripts/spec-for` does not inherit a parent module's `implements`/`depends` into child modules and does not
transitively route `exports` to dependents of the parent (verified by running `spec-for` on
`launcher/view/yolo_question.rs`, `launcher/request.rs`, `launcher/search.rs`, and `session_list/delete.rs`). TLDR:
After splitting `launcher/`'s specs into child modules and emptying `launcher/CONTRACT.md`, edits to launch dispatch,
request building, search, templates, hosts, session list, and session pane silently stop routing key product rules
(including `security`, `session-identity`, `helm-connection`, and the moved launcher contract rules). Details: Commit
`9341d19e04200aec635069311525e008c6272875` moved all 18 contract rules out of
`crates/gui/farhelm-gui/src/launcher/CONTRACT.md` into child modules (`launcher/{launch,model,recents,search}`), leaving
`launcher/CONTRACT.md` with `No rules yet.` while keeping all 33 `implements` entries on the parent. Because
`scripts/spec-for` neither inherits parent `implements` into children nor transitively routes `exports` to dependents of
the parent:

1. `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md:1-5` omits:
   - `implements`: `helm-connection` (its own `CONTRACT.md:201` `R-VKBN0` and `INTERNALS.md:218` `R-QH0VN` explicitly
     cite `R-8BYNK` in `CONTRACT/helm-connection.md`, and `launch.rs`/`request.rs`/`view/yolo_question.rs` implement
     `R-G9KB0`/`R-XRNS6`/`R-97RYH`/`R-KD04V`), `session-identity` (`R-6P0SX`/`R-KNJ10` for Replace with / Restart with
     full session references in `request.rs` and `launch.rs`), and `security` (`R-07RYQ` `HostText` escaping in
     `launch.rs`, `wake.rs`, `request.rs`, `view/yolo_question.rs`, `view/sandbox_question.rs`, `view/hook_question.rs`;
     `R-QC2AG` Tensorlake sandbox launch).
   - `depends`: `crates/gui/farhelm-gui/src/launcher/recents` — `launcher/recents/CONTRACT.md` `R-AQDRR` explicitly
     states
     `the refusal is FOLDER_INSTALLATION_MOVED, checked by LaunchDraft::refusal in crates/gui/farhelm-gui/src/launcher/request.rs`,
     which is owned by `launcher/launch`; verified `spec-for crates/gui/farhelm-gui/src/launcher/request.rs` does not
     route `launcher/recents/CONTRACT.md`.
2. `crates/gui/farhelm-gui/src/launcher/search/CONTRACT.md:1-4` omits:
   - `depends`: `crates/gui/farhelm-gui/src/launcher/recents` (`R-CK99T` in `launcher/recents/CONTRACT.md` is enforced
     by `search_view_tests.rs::enter_refuses_a_folder_from_the_previous_installation`, owned by `launcher/search`) and
     `crates/gui/farhelm-gui/src/launcher/model` (`R-KT8B8` is enforced by
     `search_tests.rs::older_model_search_groups_known_rows_and_keeps_past_launches`, owned by `launcher/search`).
   - `implements`: `helm-connection` (`R-P2EH0`/`R-QH32R` govern Enter on highlighted rows and stale/held choice refusal
     in scrollable search lists).
3. External callers of `launcher/launch` and `launcher/recents` were not updated after `launcher/CONTRACT.md` was
   emptied (only `templates/CONTRACT.md` added `launcher/model`):
   - `crates/gui/farhelm-gui/src/templates/CONTRACT.md:3`: `templates/dispatch.rs:70`, `templates/apply.rs:55`,
     `templates/editor.rs:84`, and `templates/dispatch_tests.rs:37-45` directly depend on `launcher/request.rs` /
     `launcher/launch` and rely on `R-RH01T` (quick launch uses New's snapshot/submit path), yet `templates/CONTRACT.md`
     omits `crates/gui/farhelm-gui/src/launcher/launch`.
   - `crates/gui/farhelm-gui/src/hosts/CONTRACT.md:3`: `hosts/lifecycle.rs:56` and `hosts/menu.rs:344` directly call
     `crate::launcher::launch::host_lifecycle_refusal`, yet `hosts/CONTRACT.md` omits
     `crates/gui/farhelm-gui/src/launcher/launch`.
   - `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`: `session_list/environment.rs:95` and
     `session_list/menu.rs:799,850,1019` call
     `crate::launcher::launch::{host_lifecycle_refusal, wake_owns_source, HOST_CHANGE_IN_FLIGHT}`, and
     `session_list/summary.rs:62` calls `crate::launcher::recents::explicit_before_permissions`, yet
     `session_list/CONTRACT.md` depends only on empty `launcher/CONTRACT.md`.
   - `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`: `session_pane/header.rs:539` and
     `session_pane/unavailable.rs:547` call `crate::launcher::launch::host_lifecycle_refusal`, yet
     `session_pane/CONTRACT.md` omits `crates/gui/farhelm-gui/src/launcher/launch`. Verification: Run
     `python3 -B scripts/spec-for` on `launcher/request.rs`, `launcher/search.rs`, `session_list/delete.rs`,
     `hosts/lifecycle.rs`, and `templates/dispatch.rs`. Fix: Add the missing `implements` and `depends` entries to
     `launcher/launch/CONTRACT.md`, `launcher/search/CONTRACT.md`, `templates/CONTRACT.md`, `hosts/CONTRACT.md`,
     `session_list/CONTRACT.md`, and `session_pane/CONTRACT.md`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-gui/l1` (finding), group `spec-mod-gui`, findings log line 8
