# Persisted tunnel close failure renders a blank host name when returning without HostView and before snapshot loads

Reviewed commit: 83f83eaf8bc9b6dcee37b5a2247b411e422f3c71

## TLDR

If a tunnel close fails after you switch away from a session and the host registry is unavailable or missing that host
when you return, the tunnel failure notice displays a blank host name (e.g. `:54321 → :5173: ...`) instead of the host's
name.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Persisted tunnel close failure renders a blank host name when returning without HostView and before snapshot loads

Reviewer record `tunnels-notices-and-consent/f4` (finding, log line 14); location:
`crates/gui/farhelm-gui/src/terminal/tunnels.rs:747`.

Reviewed commit: 83f83eaf8bc9b6dcee37b5a2247b411e422f3c71, b1d496d0394167900d5411f5067a565399b09953 (reviewed at tip
eb65f30ac97ace103892d916d4adaabb1ef9858b) Suggested bucket: other Confidence: confirmed proposed_drop: none
possible_cover: none TLDR: If a tunnel close fails after you switch away from a session and the host registry is
unavailable or missing that host when you return, the tunnel failure notice displays a blank host name (e.g.
`:54321 → :5173: ...`) instead of the host's name. Details: Before commit 83f83eaf (#5570), `SessionTunnels` stored
pre-formatted `HostText` failure lines that preserved `snapshot.host_name` from when the close ran. Commit 83f83eaf
replaced `Kept::failures` with `Failure::Close { listener, reason }`
(crates/gui/farhelm-gui/src/terminal/tunnels.rs:204-214) and formats the host name dynamically at render time through
`Tunnels::notice` -> `mapping_raw` -> `Tunnels::host` (tunnels.rs:436-440, 724-755):

fn host(&self, cx: &App) -> HostText { session_host_name(&self.session, cx).unwrap_or_else(|| { HostText::from_host(
self.snapshot.as_ref().map_or("", |snapshot| snapshot.host_name.as_str()), ) }) }

Concrete shipped route:

1. On a remote session `s1` whose `HostView` is missing from `Collection::Hosts` (e.g. degraded/unreadable host registry
   while `Collection::Sessions` still lists `s1`, or `Hosts` entries dropped on an unavailable refresh per
   collections.rs:348-350), the user either already had a tunnel snapshot loaded or hovered a loopback link (triggering
   `GET /api/sessions/s1/tunnels`, which does not need `Collection::Hosts`) and clicked Close / Close all.
2. User switches to `s2`; the close fails and `s1`'s old `Tunnels` entity drops once its post-close read finishes,
   leaving `Failure::Close { listener, reason }` in `SessionTunnels`.
3. User returns to `s1`. `Tunnels::for_session` creates a new `Tunnels` with `snapshot: None`. Because `HostView` is
   absent, `session_is_remote` (tunnels.rs:817-825) returns `false`, so no open-time tunnel read is sent (`snapshot`
   stays `None`), and `session_host_name` (tunnels.rs:833-840) returns `None` without falling back to
   `SessionRow.host_name` (unlike `session_list/row.rs:1057-1061` and `session_list/replace_yolo.rs:301-305`).
4. `Tunnels::host` returns `""`, so the notice renders `:54321 → :5173: <reason>` with a blank host name.

Why it is wrong: Regression from #5570's interaction with #5529's persisted close failures: previously the notice always
carried the host name from the close's snapshot, and other surfaces fall back to `SessionRow.host_name` when `HostView`
is absent. Note: supported by source analysis; no test was executed. Caveats: Only occurs when `Collection::Hosts` does
not list the session's `HostView` while `snapshot` is `None` on return to a session with a persisted close failure. How
to verify: In a test with `Sessions` listing `s1` (with `host_name: "build-box"`) and no `Hosts` collection, hover a
loopback link, answer the listing with `t1`, start Close all, switch to `s2`, refuse the close and answer the post-close
listing so old `Tunnels` drops, then switch back to `s1` and inspect `h.drawn_tunnel_notice()`. Fix: Keep a
`fallback_host: String` (captured from `self.host(cx).raw()` when recording `Failure::Close`) on `Failure::Close` and/or
have `session_host_name` fall back to `identity::named(&row.host_name, false)` when `HostView` is absent and
`row.host_name` is non-empty.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `tunnels-notices-and-consent/f4` (finding), group `tunnels-notices-and-consent`, findings log line 14
