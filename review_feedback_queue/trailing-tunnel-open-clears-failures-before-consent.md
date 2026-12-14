# Declining the tunnel consent warning clears an earlier undismissed tunnel failure notice

Reviewed commit: b1d496d0394167900d5411f5067a565399b09953

## TLDR

If a session is showing an undismissed tunnel failure notice, tunnel consent is turned off, and you Cmd-click a loopback
link and then cancel the security warning, the earlier failure notice disappears even though no new tunnel action ever
started.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Declining the tunnel consent warning clears an earlier undismissed tunnel failure notice

Reviewer record `tunnels-notices-and-consent/f3` (finding, log line 13); location:
`crates/gui/farhelm-gui/src/terminal/tunnels.rs:553`.

Reviewed commit: b1d496d0394167900d5411f5067a565399b09953, 22f84c4b71d7f15b181d626d50a799b202325de6 (reviewed at tip
eb65f30ac97ace103892d916d4adaabb1ef9858b) Suggested bucket: other Confidence: confirmed proposed_drop: none
possible_cover: none TLDR: If a session is showing an undismissed tunnel failure notice, tunnel consent is turned off,
and you Cmd-click a loopback link and then cancel the security warning, the earlier failure notice disappears even
though no new tunnel action ever started. Details: In crates/gui/farhelm-gui/src/terminal/tunnels.rs:546-566,
`Tunnels::open` calls `self.set_failures(Vec::new(), cx)` unconditionally on line 553 before checking `consented(cx)`
(line 554) or sending an open request:

self.set_failures(Vec::new(), cx); if consented(cx) { self.send_open(url, cx); return; } ...
ask_consent_about(Some(subject), mark, window, cx, move |cx| { let _ = tunnels.update(cx, |tunnels, cx|
tunnels.send_open(url, cx)); });

Concrete shipped route:

1. With tunnel consent on, a Cmd-click open (or a close) fails on session `s1`, leaving its refusal in `SessionTunnels`
   (`Kept::failures`).
2. User turns tunnel consent off in Settings (the pushed preference triggers a tunnel list re-read, which per R-14Z7Z
   does not dismiss the existing failure notice).
3. User Cmd-clicks a loopback link in `s1`: `Tunnels::open` immediately clears `Kept::failures` at line 553 before
   opening the consent warning.
4. User presses Cancel or Escape on the warning (or had moved on so `ask_consent_about` returns `None`, or Allow's
   consent save is refused and the user then presses Cancel). No tunnel open ever started, yet the earlier undismissed
   failure notice is gone.

Why it is wrong: Under R-14Z7Z and R-G4KWT (crates/gui/farhelm-gui/src/terminal/INTERNALS.md:367), undismissed tunnel
action failures stay in `SessionTunnels` "until they are dismissed or the next open or close starts". Asking and
cancelling the consent warning does not start a tunnel open; clearing before `send_open` also drops failures even when
`ask_consent_about` refuses to open because the user moved on or when `send_open` cannot build/send. Note: supported by
source analysis; no test was executed. Caveats: Narrow precondition: requires an undismissed tunnel failure notice to
still be showing after tunnel consent has been revoked (or when no UI session/operations store exists). How to verify:
Stage an undismissed open failure on `s1`, push `tunnel_consent: false`, answer the consent-triggered re-read, verify
the failure notice is still shown, Cmd-click the loopback link, click Cancel on the warning, and observe
`h.tunnel_notice()` is now `None`. Fix: Remove `self.set_failures(Vec::new(), cx);` from `Tunnels::open`
(tunnels.rs:553) and clear `Kept::failures` inside `Tunnels::start` on `Ok(())` (so an admitted open clears prior
failures, a busy open records BUSY via `self.say`, and cancelling or failing the consent warning leaves prior
undismissed failures intact).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `tunnels-notices-and-consent/f3` (finding), group `tunnels-notices-and-consent`, findings log line 13
