---
kind: fixed
---

On a Mac, ⌘-clicking some localhost links in a remote session could open a page from your Mac instead of the remote
host, without saying so. Farhelm now names the remote host when you point at such a link, and refuses the ⌘-click when it
can't open the link through a tunnel. A plain click still opens it on your Mac.

The links affected were rare: hyperlinks a program writes in an unusual form (`http:localhost:5173`, or with a space in
front), addresses longer than 4096 bytes, and addresses on port 0. Ordinary localhost links already worked this way.
A plain click needs the whole preview visible first, so for a very long address it can take a larger window.
The plan's release note says none is needed. This fragment exists because the change is a user-visible fix.
