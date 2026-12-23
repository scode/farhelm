# A remote link to IPv4-mapped loopback opens the Mac's own server

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

In the Mac app, a link in a remote session that spells loopback as an IPv4-mapped IPv6 address is treated as an ordinary
web address. A click, or a Cmd-click meant for the remote server, opens whatever listens on that port of the Mac, with
nothing saying it is the wrong machine. That is the mistake this commit set out to prevent, for one more spelling.

## Details

Bucket: `other`. The wrong page opens; no loss is established. It rests on macOS browsers connecting that address to the
Mac's own loopback, which nobody verified here. The report of plan `non-strict-loopback-mac-refusal` (at the reviewed
commit under `plans/reports/`) raised the same case and recommended leaving it unless a program is seen printing it. The
maintainer has since approved that report (27237c137) with no separate answer recorded, which may settle this.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `gui-consent/f1`

A remote session's link to IPv4-mapped loopback (http://[::ffff:127.0.0.1]:PORT) still opens this Mac's own server on
click or Cmd-click, with no remote-host warning

Location: `crates/gui/farhelm-grid-model/src/links.rs:120` (findings log line 1).

Commit: 29294c62376a62773df0e949abd260e7d1a037c7 (it introduced the separate 'where does this link lead' question; the
mapped-address exclusion was copied from the older tunnel-offer rule).

Details: loopback_port (links.rs:110-122) tests Ipv6 hosts with is_loopback() || is_unspecified() only, so
::ffff:127.0.0.1 gives None. loopback_link (terminal/tunnels.rs:282) is then None, Tunnels::destination returns
Destination::Direct before looking at the tunnel snapshot, and Destination::admit answers Route::Browser for every
modifier. A printed address of this form gets no hover at all (R-2VP7A). A program hyperlink gets its ordinary panel
without the remote-host line. The doc comment (links.rs:101-109) and the new test
loopback_is_judged_by_the_parsed_host_even_where_no_tunnel_can_go (tests/links.rs:1260) pin the exclusion on purpose.
Excluding mapped addresses is reasonable for tunnel_port, because the helm refuses to tunnel them
(crates/farhelm-helm/src/tunnels.rs:36-52, test at :687). It is wrong for loopback_port, whose own comment says None
means the link does not name the opening machine's loopback. The same product already treats the mapped form as local
when it classifies agent links: crates/farhelm-helm/src/browser.rs:61, ip.to_ipv4_mapped().is_some_and(local_ipv4). Spec
side: R-47Y29 borrows its set from R-RN9SB, which was written for the tunnel offer and does not mention mapped
addresses, so the new rule inherits the hole silently. How to verify: read the call chain above; no reproduction was
made. Fix: in loopback_port, also accept a mapped address whose IPv4 part is loopback or unspecified; keep tunnel_port
refusing it, so the link gets the existing 'can't open through a tunnel' display and refusal; name mapped addresses in
R-47Y29; move the test case to the first list.

Suggested bucket: other. The spelling is rare in practice, the harm is opening the wrong page, and no data loss route is
established. Confidence: likely; unverified premise: macOS browsers connect ::ffff:127.0.0.1 to the Mac's IPv4 loopback.

possible_cover: R-RN9SB lists the covered addresses without mapped ones, but does not say that opening them here is
accepted.

proposed_drop: none
