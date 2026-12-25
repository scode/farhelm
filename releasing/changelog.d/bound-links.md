---
kind: fixed
---

A program in a session that asks Farhelm to open a link of almost 8 MiB no longer cuts off the session's host. Before, the connection to the host could drop, and every session on it had to reconnect.

Links over 4096 bytes were already refused, by the helm; now the host refuses them first. `farhelm agent open-url` itself can't send a link of almost 8 MiB on Linux, where one argument is limited to 128 KiB, so this was rare.
