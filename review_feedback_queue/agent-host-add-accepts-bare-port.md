# Agent host add without --tailscale accepts bare host:port before Add host rejects it

Reviewed commit: 998341a6c1730f102228d4f69fd46a236db381ff

## TLDR

When an agent asks to add a non-Tailscale SSH host written as `user@host:2222`, Farhelm still asks you to approve it
and, if you click Add without editing the address first, reports to the agent that the add was accepted right before Add
host rejects the address for using `host:port`.

## Details

Commit `998341a6c1730f102228d4f69fd46a236db381ff` (#7309) added bare `host:port` validation
(`store::check_new_destination_port`) to `POST /api/hosts` (`crates/farhelm-helm/src/store.rs:9026`),
`POST /api/hosts/probe` (`crates/farhelm-helm/src/provisioning/service.rs:1413`), `POST /api/hosts/{id}/destination`
(`crates/farhelm-helm/src/store.rs:9933`), and `--ensure-hosts` (`crates/farhelm-helm/src/store.rs:9736`). `R-X2H20`
(`crates/farhelm-helm/src/client/CONTRACT.md:102-106`) says refusals where a destination is entered explain how to give
a port, exempting only destinations saved by earlier versions.

However, `ParsedAgentVerb::parse` for `AgentVerb::HostAdd` (`crates/farhelm-helm/src/agent_requests.rs:1380-1402`) and
`answer_approval` for `HostAddAnswer` (`crates/farhelm-helm/src/approvals.rs:1010-1025`) call only
`farhelm_proto::approvals::validate_host_add_destination` plus (when `tailscale` is true)
`ssh::tailscale::destination_host`. They never call `store::check_new_destination_port` (or
`store::require_usable_destination`) when `tailscale` is false. Because `POST /api/hosts/probe` with
`new_entry: Some(...)` always rejects bare `host:port`, `farhelm agent host add user@host:2222` raises an approval card
for an address the dialog's probe cannot accept; if the user clicks Add without editing, `approvals.rs:1010-1035`
returns HTTP 204, consumes the card, and returns
`AgentReply::HostAddAccepted { destination: "user@host:2222", tailscale: false }` to the agent right before
`AddHostDialog::probe` fails with 400 (`SSH reads host:port as a host name...`). Contrast `--tailscale`
(`agent_requests.rs:1388-1396`, `approvals.rs:1016-1025`), which refuses unusable Tailscale destinations before creating
a card and again on Allow so the card stays answerable. Pre-existing `require_usable_destination` rejections (`-o...`,
`podman:...`) share this gap on `AgentVerb::HostAdd`.

To verify: send `AgentVerb::HostAdd { destination: "user@dev:2222", alias: None, tailscale: false }` in a unit test and
observe that a card is created and an Allow with `user@dev:2222` returns 204 and `HostAddAccepted`.

Fix: run `store::require_usable_destination` and `store::check_new_destination_port` (when `!tailscale`, after
`validate_host_add_destination`) in both `ParsedAgentVerb::parse` (`crates/farhelm-helm/src/agent_requests.rs:1385`) and
`answer_approval` (`crates/farhelm-helm/src/approvals.rs:1013`), so agents receive the port-syntax guidance immediately
and invalid edits on a `HostAdd` card keep the card answerable.

- **Suggested bucket**: `other` (UX/ergonomics issue — wasted approval card and premature `HostAddAccepted` before the
  probe refuses; no security or data-loss impact).
- **Confidence**: confirmed (source inspection at `714c95a7238ddf6eb66c5f2e0f8ae7cdb13da44b`).
- **Possible cover**: none (`R-DS99D` at `crates/farhelm-helm/src/agent_requests/CONTRACT.md:193` and `R-M0M1Z` at
  `CONTRACT/agent-cli-launch.md:149` do not state an accepted gap for non-Tailscale `host:port`; the doc comment on
  `validate_host_add_destination` at `crates/farhelm-proto/src/approvals.rs:537` — "SSH syntax, duplicates and
  reachability remain the ordinary probe's job" — is code commentary rather than a spec acceptance).
- **Provenance**: trailing code review (`9fd21953..714c95a7`, `host-connection-and-offline/f1`).
