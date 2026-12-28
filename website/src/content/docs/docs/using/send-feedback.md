---
title: Send feedback
description: Send private feedback to Farhelm's maintainer from inside the app, or reach out on Discord or GitHub.
sidebar:
  order: 8
---

You can send bug reports, rough edges, or questions straight to Farhelm's maintainer from inside the app, without
creating an account or posting publicly. Open **?** at the bottom of the [navigation rail](/docs/using/manage-hosts/)
and select **Send feedback**.

## What gets sent

The dialog shows everything that will be sent before you click **Send**:

- **Message** (required): whatever you type.
- **How to reach you (optional)**: an email address or other contact if you want a reply. While this field is not blank,
  **Reuse for future feedback** appears checked by default so later feedback dialogs start with the same contact.
  Uncheck it or clear the field before sending if you do not want it remembered.
- **Version, App, and Operating system**: your Farhelm version, that you are using the desktop app, and your OS, shown
  under **Sent with it, and nothing else**.

## What does not get sent

Nothing else is attached — no logs, terminal output, session titles, host names, or folder paths. Nothing leaves your
Mac until you click **Send**, and agents have no command or way to send feedback on your behalf.

When you click **Send**, the [helm](/docs/how-it-works/the-pieces/) sends your message over HTTPS to a Farhelm service
that stores it privately for the maintainer. Your IP address is used only for rate limiting and is not included in the
feedback. If sending fails — for example, while offline — Farhelm says so and keeps your text in the dialog so you can
retry or copy it; nothing is queued or retried in the background. (On a timeout or dropped connection, the message may
still have arrived, so retrying can send it twice.)

## Talk in the open

If you would rather discuss something publicly or file a public issue:

- **Discord**: [Join the Farhelm Discord](https://discord.gg/G3bukxTjXR). You can also open it from **?** → **Chat on
  Discord**, or from the link inside the feedback dialog without losing your draft.
- **GitHub**: [github.com/scode/farhelm](https://github.com/scode/farhelm) for public issues and discussions.
