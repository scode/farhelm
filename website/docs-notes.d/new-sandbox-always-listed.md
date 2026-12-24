# New sandbox is listed before Tensorlake is set up

`website/src/content/docs/docs/using/start-a-session.mdx` says the Host menu offers New sandbox and New container "When
you have sandbox or container recipes set up". That is no longer true of New sandbox, which is always listed and tagged
"needs setup" while the API key or Farhelm's SSH key is missing (`CONTRACT/launcher-flow.md`, R-W2PMD). New container
still needs a host with usable Podman.

The launcher no longer shows the key-registration command. Settings → Tensorlake does, and the launcher links there
(`CONTRACT/environments-sandbox-sessions.md`, R-DHHS2).
