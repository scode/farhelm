---
kind: added
---

You can now export your Farhelm configuration to a file and import it on another machine, for example when moving to a
new laptop: Settings → Export & import saves your preferences, remote SSH hosts, launch templates, checkout settings,
custom agents, recipes, alert settings and recent GitHub repositories, and importing replaces that machine's active
configuration while keeping its own identity and the sessions running on it. Saved credentials stay out of the file
unless you opt in, and then they are stored unencrypted; importing a file without them clears the importing machine's
saved credentials, its Tensorlake API key and its ntfy token and topic (which turns alerts off until you enter them
again). Import is refused while that machine has sandboxes, containers or recipe build leftovers; delete them first.
Importing is only guaranteed between the exact same Farhelm version for now; a file from another version warns that the
result is undefined and lets you try anyway. Per-app desktop settings such as automatic updates and window layout are
not included, and the importing machine keeps its own host's permission switches.

This is the release note of the plan `config-export-import`, built as a stack of three PRs; read it against the plan's
merged state. The first PR added the file format and the helm's export, inspection and import of it (what is copied,
what is scrubbed, and how an untrusted file is checked before it touches anything). The second added the helm's
export and import endpoints, which only the desktop app can reach, and what a running helm does after an import: removed
remote hosts are disconnected, open localhost tunnels close (the new machine asks its one-time tunnel warning again), and
imported remote hosts start connecting. Remote SSH hosts arrive asking to **Take over** while the old laptop still owns
them. The third added the **Export & import** page under Settings → General and its docs: exporting picks a file in a
Save panel (credentials only with the **Include credentials (unencrypted)** box checked, which starts unchecked each
time), and importing opens the file, shows what it holds and what it would replace, and asks before replacing anything,
starting on Cancel; **Skip session confirmations** never skips that question. Settings refuses to start an import while
a session launch, host change or Settings save is in flight.
