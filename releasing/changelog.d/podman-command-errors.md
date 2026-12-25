---
kind: added
---

When a Podman check or container build fails, Farhelm shows the command's error and exit status when available. Proxy
hosts and addresses that bypass the proxy stay visible so you can check where the command tried to connect. Proxy user
names and passwords are hidden.

Context, not a separate entry: a proxy's address can be hidden too when its URL has an `@` in the path. A password shorter
than four characters is hidden only together with the user name, and a password that a tool prints in another form, such
as percent-decoded or cut short, is not recognized. The last stable release already hid passwords with `#` or `?`, so a
later fix for those is not a fix that users of stable releases can notice.
