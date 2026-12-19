# Spec rules R-B54V2, R-RGF7Y, R-5YFKT, and R-VCW6N still quote pre-#5669 UI labels and tooltips

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

Four contract rules still specify old Welcome link, version-mismatch import button, and idle update-readout hover
wording that `#5669` renamed in the desktop app.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Spec rules R-B54V2, R-RGF7Y, R-5YFKT, and R-VCW6N were left stale by UI wording rewrites in #5669

Reviewer record `copy-settings-and-chrome/f5` (finding, log line 6); location:
`CONTRACT/feedback-announcements-help.md:33`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

Commit `6add9ae0fa3031f713300ec3e064f2615a818e5d` updated `R-KRCD6`, `R-5HNH1`, `R-5X29S`, and `R-SWM7Z` in
`CONTRACT/feedback-announcements-help.md` and `CONTRACT/helm-connection.md`, but left four other rules naming exact UI
strings/descriptions stale:

1. **`CONTRACT/feedback-announcements-help.md:33,180` (`R-B54V2`)** and **`CONTRACT/session-view.md:48` (`R-RGF7Y`)**:
   Both still name the Welcome link **Read Get started**, whereas `crates/gui/farhelm-gui/src/welcome/content.rs:126`
   renamed it to **Get started guide ↗** (`CONTRACT/feedback-announcements-help.md` was already edited by this commit).
2. **`CONTRACT/settings-and-preferences.md:445-446` (`R-5YFKT`)**: Still says the version-mismatch confirming answer is
   **Try to import it anyway**, whereas `crates/gui/farhelm-gui/src/settings/transfer.rs:786` renamed `MISMATCH_CONFIRM`
   to **Import anyway**.
3. **`crates/gui/farhelm-gui/src/desktop/INTERNALS.md:57` (`R-VCW6N`)**: Still states "An idle installed app's hover
   also explains that the readout turns red once a newer version is installed and then offers the restart menu", whereas
   `crates/gui/farhelm-gui/src/update_readout.rs:272` rewrote `idle_tooltip` to
   `"Farhelm {running}. When a newer version is ready, this highlights so you can restart to update."` (no longer
   mentioning turning red or the menu).

How to verify: Compare the quoted lines in those four spec files against
`crates/gui/farhelm-gui/src/welcome/content.rs:126`, `crates/gui/farhelm-gui/src/settings/transfer.rs:786`, and
`crates/gui/farhelm-gui/src/update_readout.rs:272`.

Fix: Update `R-B54V2` and `R-RGF7Y` to name **Get started guide**, `R-5YFKT` to name **Import anyway**, and `R-VCW6N`
(or `idle_tooltip`) so the hover contract and implementation agree.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-settings-and-chrome/f5` (finding), group `copy-settings-and-chrome`, findings log line 6
