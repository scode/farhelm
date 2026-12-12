# The tunnel hover can still name a host by an alias now used by another host

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f

## TLDR

After a rename, a tunnel preview can still use the old host name even if another host has taken it.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `link/l36`, log line 105, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/terminal/tunnels.rs:265-269,380-391`

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f, checked at f677bd92fbe8e8a2e05117c293808c31e9ce5f61.

TLDR: After renaming a host in Settings, even a fresh link hover can keep saying that a tunnel goes to its old name.
That name can now describe another host. Cmd-click still opens the port on the originally selected host.

Details: crates/gui/farhelm-gui/src/hosts/settings.rs:321-331,748-754,1064-1076 supports alias changes.
crates/farhelm-helm/src/hosts.rs:1252-1267,1305-1314 stores and publishes the changed alias, which aggregate.rs:120-135
uses as the displayed host. tunnels.rs:515-525 captures it on GET.

At tip session_pane.rs:494-534 under crates/gui/farhelm-gui/src leaves the same selected reachable session mounted.
direct_agent/view.rs:2356-2376 checks only Tunnels::stale, which at terminal/tunnels.rs:259-270 compares only consent
once the listing has been read. An earlier successful read suppresses a fresh hover request (:203-216,273-300).
direct_agent/links.rs:252-257,315-319,345-365 then displays the saved name via terminal/tunnels.rs:380-391. Cmd-click
still opens by session key (links.rs:768-771, terminal/tunnels.rs:429-441).

R-SD8RV CONTRACT/hosts-connection.md:39-40 requires the current alias everywhere except host details, and R-EAST9
CONTRACT/open-url-and-tunnels.md:54-56 and R-99F5K direct_agent/CONTRACT.md:205-214 at tip require naming the host.
Resolve the hint label by stable host ID from the pushed registry or invalidate the listing on identity label change.

Check rename with consent unchanged, then hover again.

Bucket other, confirmed source for stale name. No automatic retarget, trust bypass, adoption or runtime behavior
established. Reuse of the previous alias could mislead a user but requires reading a stale name, not an established
unauthorized route. An actual retarget across a security decision would raise the bucket.

possible_cover: inherited from the terminal's existing listing cache, new ACP disclosure depends on it. proposed_drop:
false. Basis: R-99F5K refresh on listing change does not explicitly except stale host names from R-SD8RV. Reviewed
revision direct_agent/view.rs:1775-1786, R-SD8RV detail CONTRACT/hosts-connection.md:265-273 only exempts host details.
The alias change alone suffices. No need to assume adoption. A renamed entry is still the same owner.
crates/farhelm-helm/src/sessions.rs:815-868 scopes routing by host and session with a second cache check, and
tunnels.rs:241-249,413-424 refuses reuse with mismatched known owner identity. No evidence of an automatic cross-host
retarget by alias.
