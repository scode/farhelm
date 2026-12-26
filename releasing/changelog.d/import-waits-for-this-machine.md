---
kind: fixed
---

**Settings → Export & import** now refuses an import until this machine's own host has connected to this Farhelm, and
while Farhelm knows that this host's identity has changed or matches another host's, even after a failed **Retry**.
Otherwise an SSH host in the file that was in fact this same machine could keep the permissions, credential choices and
outbound tunnels it had on the other machine.

The question says what to do, such as **Take over** in Hosts. Restarting Farhelm clears its memory of the conflict,
and an identity reported on another protocol version does not trigger the refusal.

Context, not part of the entry: the change in `app-opens-when-managed-elsewhere.md` lets the app open while another Farhelm
manages this machine, which is when Take over is the way out. If that ships later than this, only a host whose identity
changes while the app is open leads to this refusal, and Take over stays out of the entry.
