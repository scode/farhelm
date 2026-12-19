# Tunnel list offline note claims open tunnels "stay active" when the host goes offline

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

The tunnel list popover tells users that open tunnels "stay active even if the host goes offline", when traffic actually
fails while the host is disconnected and only the local listening port stays bound until reconnect.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Tunnel list note says 'Open tunnels stay active even if the host goes offline', contradicting R-PSNSB

Reviewer record `copy-sessions-terminal-and-smoke/f4` (finding, log line 4); location:
`crates/gui/farhelm-gui/src/terminal/tunnels.rs:1357`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other (inaccurate status note in the tunnel popover; no security or data-loss impact).
- Confidence: confirmed.
- `proposed_drop`: none
- `possible_cover`: none

In `crates/gui/farhelm-gui/src/terminal/tunnels.rs:1357`, commit `6add9ae0fa3031f713300ec3e064f2615a818e5d` changed the
`TunnelList` subtitle from `"Local listeners stay open while the host is offline"` to
`"Open tunnels stay active even if the host goes offline"`. Under `CONTRACT/open-url-and-tunnels.md` R-PSNSB, a host
disconnect ends active relays and fails new tunnel connections until the host reconnects; under R-C5RDQ and R-SGXW9, the
local listener remains bound (and closeable) while the host is offline rather than actively forwarding traffic.

- Verification: Read `crates/gui/farhelm-gui/src/terminal/tunnels.rs:1352-1360` and `CONTRACT/open-url-and-tunnels.md`
  (`R-PSNSB`, `R-C5RDQ`, `R-SGXW9`).
- Fix: Reword to indicate that the tunnel stays open/bound and reconnects when the host returns, without claiming it
  stays active while offline (e.g., `"Open tunnels stay open while the host is offline and resume when it reconnects"`
  or `"Local tunnel ports stay open even if the host goes offline"`).

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-sessions-terminal-and-smoke/f4` (finding), group `copy-sessions-terminal-and-smoke`, findings log line 4
