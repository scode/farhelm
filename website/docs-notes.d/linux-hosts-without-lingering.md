# Linux hosts without lingering can end sessions at logout

On a Linux host whose account does not linger, sessions may end when the account's last login ends, and Farhelm's own
SSH connection can be that login (R-X1JQC, `CONTRACT/durability-and-upgrades.md`; R-QS055,
`CONTRACT/hosts-provisioning.md`).

- The page on adding a remote host says only that Farhelm starts at login there instead of at boot.
- Pages that say sessions keep running when the app closes do not mention this exception.
- Setup and Update still finish on such a host. Their message carries the command an administrator can run.
