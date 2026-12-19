# Host settings Connection sidebar item omits unsaved indicator for hidden saving or refused Destination/Alias drafts

Reviewed commit: c650f63b27002775536278e30e2999fb3a028836

## TLDR

If you edit a host's Destination or Alias in Host settings, click Save, and switch to another section before the save
finishes, nothing in the sidebar shows that Connection still has a save in flight or a refused unsaved edit. Pressing
Escape or Close from that other section then either stays open silently or asks "Discard unsaved changes in Connection?"
with no visual cue on Connection.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Host settings Connection sidebar item omits unsaved indicator for hidden saving or refused Destination/Alias drafts

Reviewer record `host-settings-unsaved-codex-tailscale-ntfy/f1` (finding, log line 7); location:
`crates/gui/farhelm-gui/src/hosts/settings.rs:1609-1620`.

- Reviewed commit: `c650f63b27002775536278e30e2999fb3a028836` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other (minor UI/discoverability inconsistency and inaccurate doc comment; no security or data-loss
  impact, and the close prompt still names Connection).
- Confidence: confirmed (source inspection).
- `proposed_drop`: none
- `possible_cover`: none (reconciled with sibling group `host-settings-sidebar` candidate `l2`: `R-VJ0D4` describes
  Checkouts/Credentials dots without accepting the Connection omission).

Reconciled against `R-48RSY` (`CONTRACT/hosts-connection.md`), `R-VJ0D4`
(`crates/gui/farhelm-gui/src/hosts/INTERNALS.md:57-65, 200-245`), and `HostSettingsDialog::show()`
(`crates/gui/farhelm-gui/src/hosts/settings.rs:1231-1244`). Switching away from Connection with an idle open Destination
or Alias field cancels that field (`show()` clears `self.editing`), per `R-48RSY`. However, switching away while a
Destination or Alias save is in flight intentionally keeps `self.editing = Some(field)` across switches, and if that
save is refused while another section is shown, the field stays open off-screen with what was typed (`R-48RSY`). Commit
c650f63b27002775536278e30e2999fb3a028836 (#5705) updated `close_state()` and `dismissed()`
(`settings.rs:253-285, 1087-1114`) so that Connection's off-screen saving field holds close and its off-screen refused
draft triggers "Discard unsaved changes in Connection?" on Escape or Close (`R-VJ0D4`). Yet
`HostSettingsDialog::page_edited()` (`settings.rs:1609-1620`) still unconditionally returns `false` for
`Page::Connection`, with a doc comment asserting "The other pages save as you make each change, so they never do" —
which is false for Connection's Destination and Alias fields. Neither `R-48RSY` nor `R-VJ0D4` explicitly accepts or
forbids a Connection sidebar dot (`R-VJ0D4` merely describes the dots on Checkouts and Credentials from before #5705
added Connection to the close question). Verified by source inspection of `settings.rs:1087-1114, 1231-1244, 1577-1620`
and `settings/tests.rs:2698-2745`. Fix: either have `page_edited(Page::Connection, cx)` return
`self.editing.is_some_and(|f| self.input(f).draft().is_saving()) || self.connection_unsaved(cx)` (updating `R-VJ0D4` and
tests), or explicitly state in `R-VJ0D4` and fix the stale comment on `page_edited` if Connection is intentionally
dot-free.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `host-settings-unsaved-codex-tailscale-ntfy/f1` (finding), group `host-settings-unsaved-codex-tailscale-ntfy`,
  findings log line 7
