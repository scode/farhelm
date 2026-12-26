# SSH logins that force a fixed command

- Farhelm skips up to 64 KiB of text that a remote shell's startup files print (R-XTWEW). To tell where that text ends,
  it needs the login shell to run the command it sends.
- Easy to miss: a login that forces a fixed command (`command=` in `authorized_keys`, or `ForceCommand`) can therefore
  not connect any more, even when the command runs Farhelm's own proxy. That is an accepted gap.
- It probably belongs with the requirements for SSH hosts. No page mentions it.
