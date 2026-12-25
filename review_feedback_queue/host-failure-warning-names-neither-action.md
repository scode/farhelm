# 'Setup or update needs attention' does not say which one failed, or that it failed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a host's setup or update fails, the row above the session list reads 'Setup or update needs attention'. The user
cannot tell whether a new host was never installed or an ordinary update failed, or even that something failed at all.
They have to open Hosts to find out.

## Details

The text is the constant `SETUP_WARNING` in `crates/gui/farhelm-gui/src/session_list/attention.rs:285-289`.
`crates/gui/farhelm-gui/src/hosts/status.rs` keeps the two facts apart (`HostWarning.setup` and `HostWarning.update`,
about 272 to 281), but `warned()` (about 355) flattens them to one flag before the list sees them.

Verify: read the constant and the flattening. Fix: pass the action on and say 'Setup failed' or 'Update failed'. A run
that ended without a known result can keep softer words.

Suggested bucket: `other`, because the reason is one click away in Hosts, so this costs a moment of doubt.

Confidence: Confirmed from source.

Possible cover: R-JPHQX specifies the wording. It gives no reason for leaving out the action or the failure.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
