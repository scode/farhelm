# The revised open-failure guarantee misses approval card failures

Reviewed commit: 15dfec7d3947ce15fb3031627d42efb60defb2b5

## TLDR

The promise to report browser failures misses opens from approval cards.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `link/l8`, log line 74, reviewed `15dfec7d3947ce15fb3031627d42efb60defb2b5`.

Location — `CONTRACT/open-url-and-tunnels.md:94-95,357-364`

TLDR: Choosing Tunnel and open on an approval card can fail without the promised desktop notice, even while viewing the
corresponding session.

Details: R-14Z7Z now says “Tunnel read, open and close failures show in a dismissible notice below the top row, even
with no pill”. Its detail adds no exception. crates/farhelm-helm/src/approvals.rs:582-585 acknowledges the answer before
crates/farhelm-helm/src/browser.rs:146-164 attempts the actual open. An error from tunnels.rs:469-473 goes back to the
agent caller (R-WD0ER, CONTRACT/open-url-and-tunnels.md:20-21,120-127).
crates/gui/farhelm-gui/src/approvals/tunnel.rs:148-160 only gets the answer result and triggers listing reads via
terminal/tunnels.rs:233-240. A successful listing has no open error field (crates/farhelm-helm/src/tunnels.rs:477-484).
The GUI’s tunnel notice cannot know the open failed. Either scope the promise explicitly to GUI-initiated tunnel
commands if intended per spec-lore/HISTORY.md:1116-1121, or relay the eventual failure to the session's notice.

Check a native dispatch refusal after an accepted card. Other, confirmed source discrepancy, no runtime observation.

possible_cover: heading “The tunnel pill” could intend only native GUI commands, but no explicit exception.
proposed_drop: false.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 the answer receipt and open result still go to distinct callers
(crates/farhelm-helm/src/approvals.rs:582-585, browser.rs:128-133,146-164). approvals/tunnel.rs:148-160 and
terminal/tunnels.rs:177-178,233-240 still carry only the session and trigger listing reads. Confirmed missing desktop
reporting for this path under the literal R-14Z7Z, not a silent failure to the requesting CLI. No source evidence that
the revised wording was meant to change the approval protocol.
