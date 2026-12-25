# Settings and the docs never say that phone alerts stop while the computer sleeps

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with agents on a remote host turns on phone alerts, reads "Keep the Farhelm window open to receive alerts",
leaves the window open and walks away. The laptop goes to sleep, as it normally does when nobody touches it. The remote
agent works on and then asks a question. No alert comes, and the user, who did what the page asked, takes the silence to
mean that nothing needs them.

## Details

Alerts are decided and sent by the helm, which runs inside the desktop app (R-VKFFW), so a sleeping computer sends none.
A search of `crates` and `packaging` found nothing that keeps the computer awake. The words are `INTRO`
(`crates/gui/farhelm-gui/src/settings/ntfy.rs:97`) and the caution at the end of the website's ntfy section
(`website/src/content/docs/docs/using/session-list.mdx`), which says that the app can stay in the background as long as
it is not closed. `get-started/first-session.mdx:59` says that putting the Mac to sleep leaves running agents alone,
which strengthens the wrong belief.

Fix: say beside Enable ntfy alerts and in the docs that alerts also need the computer awake. An option to keep it awake
while alerts are on would go further. That a wait which began during the sleep is not reported after waking either, when
the host's connection was lost, is a separate defect: `wait-begun-offline-never-alerts.md`.

Confidence: confirmed from source and docs for the missing words. That a sleeping computer sends nothing is general
knowledge and was not observed. Suggested bucket: `other`: a sleeping computer going quiet can be guessed, and the
immediate fix is a sentence. `high` is arguable, since it is the ordinary away-from-desk case.

Possible cover: R-VKFFW (`CONTRACT/notifications-alerts.md`) is a known gap for a closed window only.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
