# Non-strict OSC 8 loopback URIs and overlong printed loopback URLs bypass Mac destination refusal

Reviewed commit: 7a7add6c09ba55bd051fcbdec34817b4101175f0

## TLDR

A remote terminal program can emit a hyperlink whose parsed destination is `http://localhost:5173/...` (for example with
a leading space, `http:localhost:5173/...`, or a >4096-byte printed URL with `/../`) that displays cleanly with no
mismatch warning, bypasses Mac known-destination refusal and remote-host warnings, and opens the Mac's own localhost
even on Cmd-click.

## Details

Bucket: `highest`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Non-strict OSC 8 loopback URIs and >4096-byte printed loopback URLs bypass Mac known-destination refusal and open locally even on Cmd-click

Reviewer record `link-tunnel/f5` (finding, log line 5); location: `crates/gui/farhelm-gui/src/terminal/tunnels.rs:409`.

Reviewed commit: 7a7add6c09ba55bd051fcbdec34817b4101175f0 Suggested bucket: highest Confidence: confirmed Proposed drop:
none Possible cover: crates/gui/farhelm-gui/src/terminal/CONTRACT.md (R-SZ05K detail narrows to links "that meet the
tunnel URL length limit and other URL checks", but neither R-SZ05K nor R-47Y29 accepts bypassing Mac loopback protection
for craftable OSC 8 loopback targets or Cmd-clicking them onto the local Mac; see also spec summary-vs-detail
discrepancy in f6)

TLDR: A remote terminal program can emit a hyperlink whose destination is `http://localhost:5173/...` (for example with
a leading space, `http:localhost:5173/...`, or a >4096-byte printed URL with `/../` that parses to a short localhost
URL). Because Farhelm checks whether a link is a loopback target using stricter rules than the opener uses, it treats
the link as an ordinary non-loopback URL: it never waits to confirm whether the session runs on this Mac, shows no
remote-host warning, and opens the Mac's own localhost even when the user Cmd-clicks expecting a remote tunnel.

Details:

- `AttachedTerminal` opens OSC 8 hyperlinks using `link_web_target`
  (`crates/gui/farhelm-gui/src/terminal/attached.rs:2442-2445`), which calls `web_target(&link.uri, false)`
  (`crates/gui/farhelm-grid-model/src/links.rs:84-102`). With `plain == false`, `web_target` accepts any
  WHATWG-parseable `http`/`https` URL, including:
  - leading/trailing spaces (`" http://localhost:5173/admin"`),
  - schemeless-slash form (`"http:localhost:5173/admin"`),
  - DEL `\u{7f}` or BOM `\u{feff}` in the URI,
  - any length allowed by OSC 8 (up to 2083 bytes;
    `crates/farhelm-terminal-emulator/src/snapshot/v1/wire.rs:438, 469-482` permits all non-C0 bytes up to 2083 bytes).
- `LinkDisclosure` (`crates/gui/farhelm-grid-model/src/link_disclosure.rs:275`) also parses OSC 8 links with
  `web_target(&link.uri, false)`, so an OSC 8 hyperlink with raw URI `" http://localhost:5173/admin"` or
  `"http:localhost:5173/admin"` and visible label `http://localhost:5173/admin` displays clean host `localhost:5173`,
  target `http://localhost:5173/admin`, and NO mismatch warning.
- However, `Tunnels::destination` (`crates/gui/farhelm-gui/src/terminal/tunnels.rs:405-411`) gates its entire `Unknown`
  / `Remote` classification on `tunnel_port(uri)` (`crates/gui/farhelm-grid-model/src/links.rs:119-134`), which rejects
  `uri.len() > 4096` AND calls `web_target(uri, true)` (strict `plain == true` mode requiring `http://`/`https://`
  prefix and rejecting spaces/controls — pinned in `crates/gui/farhelm-grid-model/tests/links.rs:1146-1156`).
- Concrete trigger routes (source-verified):
  1. **OSC 8 hyperlink in a remote terminal**: A remote program emits
     `\x1b]8;; http://localhost:5173/admin\x1b\\http://localhost:5173/admin\x1b]8;;\x1b\\` (or
     `http:localhost:5173/admin`). `link_web_target` resolves to `http://localhost:5173/admin`, while `tunnel_port`
     returns `None`, so `Tunnels::destination` returns `Destination::Direct`. On macOS: (a) before the first tunnel read
     succeeds, neither plain click nor Cmd-click is refused; (b) after the tunnel read succeeds for a remote host, the
     OSC 8 panel shows `http://localhost:5173/admin` with no mismatch warning and NO "This is port 5173 on <host>, not
     on this Mac" hint; (c) even a Cmd-click falls through `attached.rs:2663` (`matches!(press.destination, Remote(_))`
     is false) directly to `cx.open_url("http://localhost:5173/admin")` on the user's Mac.
  2. **Overlong (>4096-byte) printed loopback URL in a terminal or direct-agent transcript**: As shown in commit
     `06b9eff970`'s own test (`a_shorter_serialization_cannot_qualify_an_overlong_link_for_a_tunnel`,
     `direct_agent/tests.rs:4006`), a 4097-byte printed URL `http://localhost:5173/<1356×€>/../end` passes
     `web_target(url, true)` and serializes to `http://localhost:5173/end`, while `tunnel_port` returns `None`.
     `Tunnels::destination` returns `Destination::Direct`, so before session locality is known — and even on Cmd-click
     in a remote session — `direct_agent/links.rs:795-807` and `attached.rs:2663-2672` open `http://localhost:5173/end`
     directly on the user's Mac with no warning or refusal.
- Bucket note: Recorded in `highest` because an untrusted remote terminal/agent controls the OSC 8 URI and printed text
  and can make a loopback URL appear completely normal (`http://localhost:5173/admin` with no mismatch warning) while
  bypassing Mac loopback destination protection (`R-47Y29`, `R-EAST9`) so even a Cmd-click navigates the user's local
  browser to the Mac's own loopback service (e.g., triggering state-changing GET endpoints or local dev services).
- How to verify: In `crates/gui/farhelm-gui/src/terminal/attached/tests.rs`, attach an OSC 8 hyperlink with label
  `"http://localhost:5173/admin"` and URI `" http://localhost:5173/admin"` (or `"http:localhost:5173/admin"`) on a Mac
  remote session before answering the tunnel read (and after answering `available: true`), then Cmd-click it:
  `h.cx.opened_url()` becomes `Some("http://localhost:5173/admin")` with no refusal and no tunnel hint.
- Fix: Separate "is the parsed target a loopback address in R-RN9SB's set?" from "can the helm tunnel these raw bytes?"
  (or normalize/reject non-strict OSC 8 loopback URIs consistently). Specifically, any link whose parsed `web_target`
  host is in R-RN9SB's loopback set must wait for known session locality before opening on macOS and must never silently
  open the Mac's own loopback on Cmd-click; for OSC 8 links whose raw URI differs from strict `tunnel_port` (spaces,
  `http:localhost`, >4096 bytes), either refuse Cmd-click with an explicit explanation or apply the loopback
  warning/refusal based on the parsed `Url`.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `link-tunnel/f5` (finding), group `link-tunnel`, findings log line 5
