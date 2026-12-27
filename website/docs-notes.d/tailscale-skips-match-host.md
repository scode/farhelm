# `Match host` blocks don't apply with Tailscale on

`get-started/add-a-remote-host.mdx` and `using/manage-hosts.mdx` offer the Tailscale setting without its side effect on
SSH settings: Farhelm passes SSH the machine's Tailscale address, so `Match host` blocks that name the host don't apply.
`Host` and `Match originalhost` blocks do (R-4B4CD, `crates/farhelm-helm/src/client/CONTRACT.md`).

In those blocks too, `%h` expands to the Tailscale IP. Check key and certificate paths. An explicit path avoids the
substitution. Where supported, `%n` uses the name entered in Farhelm (`crates/farhelm-helm/src/ssh/tailscale.rs`).
