# A disconnect can erase proof of deletion before the tunnel watcher runs

Reviewed commit: 6e2f7dc0b62d94066eed85da8e8ce3690b3a6a20

## TLDR

After a lost deletion reply, the host can confirm the session is gone and then disconnect, leaving its local port
listening until another complete list or shutdown.

## Details

Review hosts-4/l4 at 6e2f7dc0b62d94066eed85da8e8ce3690b3a6a20

crates/farhelm-helm/src/sessions/CONTRACT.md:787-793 (R-05VEM) requires closure once a complete list omits the session.
manager.rs:8077-8093,8127-8129 publishes completeness only for the current incarnation and bumps a coalescing feed. A
disconnect changes that incarnation (manager.rs:2873). tunnels.rs:278-304 waits on a shared gate before inspecting only
latest state. If both changes land before inspection, lines 330-346 keep the tunnel, even if the disconnect happens
during the cache query. No further complete list is guaranteed. The lost-answer test waits for closure with the
connection up. Check the ordering with the gate held across both updates. Retain complete-list observations for existing
listener generations at complete-list acceptance and drain after releasing cache locks per R-N6T5H.

Suggested bucket: other, a retained listener, no demonstrated loss of work. Confidence: confirmed from source.

Possible coverage: R-05VEM keeps tunnels on disconnect alone, not after an accepted complete omission.

Lifetime clarification from static review: tunnels.rs:397-439 keeps the kernel port bound and accepting, but routing
fails while offline and an existing relay ends on disconnect (R-PSNSB). No active forwarding or persistent on-screen row
is claimed. Once the session disappears there need be no card to close it from (tunnels.rs:1942-1944). No timer on Entry
frees it. Another observed complete omission, local close (693-725), revoking consent (preferences.rs:338), host cleanup
(hosts.rs:2401) or quit (lib.rs:1753) releases it. Offline it can occupy a port for the rest of the helm run. A later
cut list can likewise mask an omission. The effect established here is the retained local listener. R-N6T5H requires
deciding absence under the mutation gate. Retain evidence separately from the data-free fleet feed (R-Q2CWP), then
decide under the gate after leaving the cache lock. R-9HWHF's 30-second connected poll cannot resolve prolonged
disconnection.
