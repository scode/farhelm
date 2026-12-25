---
kind: fixed
---

**Settings → Export & import** now refuses an import until this machine's own host has connected to this Farhelm, and
while Farhelm knows that this host's identity has changed. The question says what to do, such as **Take over** in Hosts.
Before, an SSH host in the file that was in fact this same machine could keep the permissions, credential choices and
outbound tunnels it had on the other machine.

Context, not part of the entry: the change in `app-opens-when-managed-elsewhere.md` lets the app open while another Farhelm
manages this machine, which is when Take over is the way out. If that ships later than this, only a host whose identity
changes while the app is open leads to this refusal, and Take over stays out of the entry.
