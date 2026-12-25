# The Linux app opens a remote session's localhost link on the user's own machine unwarned

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

In the Linux desktop app, clicking a localhost link printed by a session on a remote host opens whatever is listening on
that port of the user's own computer. Nothing says it is the wrong machine. The Mac app now warns about exactly this.

## Details

Bucket: `other`. The wrong page opens; no loss is established, and the Linux app is not packaged yet. The "Tunnels from
remote sessions on Linux" entry in `TODO.md` would remove most of this but does not cover the test's false reason.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `gui-consent/f2`

The Linux desktop app still opens a remote session's localhost link on the user's own machine with no wrong-machine
warning; the new rule is Mac-only and the new test's stated reason for that is false

Location: `crates/gui/farhelm-gui/src/terminal/tunnels.rs:569` (findings log line 7).

Commit: 29294c62376a62773df0e949abd260e7d1a037c7 (it wrote the rationale and a test that pins it; the Mac-only early
return is older).

Details: Tunnels::destination (terminal/tunnels.rs, 'if platform != Platform::Mac { return Destination::Direct; }')
answers before looking at where the session runs, so Destination::admit routes every click to the browser with no hint
and no refusal. The direct-agent transcript uses the same function. R-76AVN (CONTRACT/helm-connection.md:102) says the
desktop app embeds its helm on 'macOS and Linux alike', and hosts can be remote there too, so the wrong-machine case
exists on Linux. The new test a_loosely_spelled_loopback_link_opens_directly_where_loopback_is_right
(terminal/attached/tests.rs) gives as its reason that such a link 'of a local session, or anywhere off a Mac, already
names the right machine'. That is untrue for a remote session on Linux; its Linux case never sets up or considers a
remote session. R-47Y29 (CONTRACT/open-url-and-tunnels.md:59, :263) states the general principle, that a loopback URL is
local only when the session runs on this machine, then limits the protection to the Mac app without giving a reason.
Only the tunnel itself has a stated platform limit ('Tunnels open only in the Mac app'), and this commit separated the
warning from the tunnel offer. How to verify: read the early return and the test; no reproduction was made. Fix: either
show the remote-host line (without a tunnel offer) and require the same known destination off a Mac, or have R-47Y29 say
the gap is accepted and why, and correct the test's comment.

Suggested bucket: other. The harm is opening the wrong page; no data loss route is established, and the Linux app is not
packaged yet (R-8QWNH, R-G90Z4). Confidence: confirmed from source, not from execution.

possible_cover: R-47Y29, R-2VP7A and R-99F5K all say 'In the Mac app' or 'on macOS', so the code meets the rule as
written. None says the Linux behaviour is accepted or why.

proposed_drop: none

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds the approval card for the same
kind of link. In the Linux app, an agent on a remote host starts a dev server and asks to open its localhost address.
The card says "This link points to your own machine or local network. It needs separate permission even when public
links are allowed." The user expects the agent's page, presses Allow, and gets a connection error or an unrelated
program on their own computer. Always allow then repeats this for later links with no card.

`tunnel::offer` returns `NotOffered` on Linux (`crates/gui/farhelm-gui/src/approvals/tunnel.rs:47-53`), so the card
falls back to the local-network note (`approvals/model.rs:166-173`, words at `108-133`). The request already says that a
tunnel would apply (`tunnel_available`, `crates/farhelm-helm/src/approvals.rs:487-489`), so the card can tell that the
server is on the other host. On the Mac the same request explains that the port is on that host and that opening it
directly would reach this Mac. A fix gives Linux the same explanation without the tunnel answer. The test
`link_cards_offer_the_answers_their_kind_and_platform_allow` pins the present fallback. `R-34JY5` limits the tunnel
answer to the Mac app and does not cover the explanation. Suggested bucket: other. Confirmed from source, not run; main
at `f3cacd97a` still has it.
