---
kind: fixed
---

Farhelm can now sign in to a host behind a jump host when your shell's startup file (such as `~/.zshenv`) replaces
`PATH`. Before, such a sign-in always failed.

The jump goes through a small helper that was looked up in `PATH`. When the helper's path has unusual characters, such
as a space, Farhelm lets SSH make the jump without it. The only difference then is that a wrong password for a jump host
can be asked for again.
