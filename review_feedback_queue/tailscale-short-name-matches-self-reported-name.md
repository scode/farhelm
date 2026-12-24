# A Tailscale host added by short name can resolve to another machine that reports the same name

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a host was added in Tailscale mode under a short name such as `dev`, any other machine in the tailnet that calls
itself `dev` is an equal match. While the real machine is in the tailnet, the host becomes unreachable. Once the real
machine has left, Farhelm silently connects to the other one, trusts its host key, and can ask the user for a password
or verification code that is then sent to it.

## Details

Bucket: `highest`. A password or verification code the user types can go to another machine whose key Farhelm has just
pinned as trusted. Uncertain: it needs a hostile or mis-named node inside the user's own tailnet and the real node's
absence, and rests on Tailscale's documented meaning of HostName. The refusal in case (a) alone would be other.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-4/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: None of these accepts the behavior. R-HG9BC gives the same risk as its reason but pins the
peer for Uninstall only. (CONTRACT/hosts-connection.md R-8NGCK, R-FQ3VN, R-HG9BC, R-NEN0F)

Location: `crates/farhelm-helm/src/ssh/tailscale.rs:682`.

`Status::resolve` (`crates/farhelm-helm/src/ssh/tailscale.rs:660-710`) first looks for an exact full DNS name or IP; for
a dotless name it then accepts, in one tier, peers whose `host_name` equals the name OR whose DNS name's first label
equals it (`tailscale.rs:681-685`). HostName in `tailscale status --json` is the machine's self-reported OS hostname;
the control plane guarantees uniqueness only for the DNS name. So (a) a node reporting HostName `dev` next to the
genuine `dev.<tailnet>` gives two matches and a refusal at 687-693, although MagicDNS resolves `dev` uniquely; (b) when
no node has the DNS label `dev` any more (the genuine node was removed, was ephemeral, or was renamed and later
removed), the self-named node is the only match. `resolve_peer` then writes that node's own advertised keys into the
private known-hosts file (`tailscale.rs:466-472, 786-812`), and the options set StrictHostKeyChecking=yes against that
file (151-169), so OpenSSH's check passes and the pin gives no protection: a changed machine produces no warning. The
interactive sign-in (`crates/farhelm-helm/src/ssh_sign_in.rs`) then presents that node's password / keyboard-interactive
prompts under the registered host's name. For the sessions connection the supervisor identity check happens only after
SSH login, so it cannot protect the typed answer.

How to verify: call `Status::resolve` with "dev" and one peer whose DNSName is other.tail.example. and HostName is dev;
it resolves.

Fix: match the DNS label first and consult HostName only for nodes with an empty DNSName (from memory, what Tailscale's
own CLI does; not checked), or refuse HostName-only matches and name the DNS name to enter; and/or store the resolved
full DNS name at registration.

Limits of the harm: a sessions connection to the wrong machine stops at the identity check when an identity is on
record, and an Update is refused on a different reported identity
(`crates/farhelm-helm/src/provisioning/service.rs:3445-3470`). What is established is the misdirected sign-in answer,
not work running on the wrong machine. R-MXNY1 was checked and does not cover this.

Confidence: likely; the code path is confirmed from source, the unverified premise is that HostName is self-reported and
not unique (documented as such by Tailscale, from knowledge).

Possible cover: R-8NGCK's summary allows 'a node name' as destination but does not say a self-reported name is trusted;
R-FQ3VN covers key verification only against the node chosen. Neither accepts this. R-HG9BC
(`CONTRACT/hosts-connection.md`) says 'the same name can come to resolve to another machine' and for that reason pins
the peer for Uninstall only; it neither covers sign-in nor accepts the risk for it. R-NEN0F (a changed identity is asked
about) acts on the supervisor's identity, which is only read after SSH login.
