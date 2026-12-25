# The launcher doesn't show that a launch is waiting for its checkout folder

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After the user picks "Start guarded session instead" for a managed checkout, Farhelm looks up the folder again before
starting. During that wait the form looks as if nothing had been pressed. The user may edit the form because of that,
which cancels the launch.

## Details

Bucket: `other`. The launch goes out by itself when the lookup answers. The harm is a form that seems to ignore a press.

This is what remains of a finding from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631`: a second
press of Launch during the wait showed a refusal, and the session then started without opening. The maintainer decided
that part on 2026-12-24 (see this file's name in `TRIAGE_OUTCOMES_ARCHIVE.md`), and the plan
`launch-answers-tell-the-truth` fixed it. The second press now takes over the waiting launch. The whole-product
user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 added the rest afterwards, so nobody has decided it
yet. The plan left a busy look for the button unbuilt.

After "Start guarded session instead" the question closes and the form comes back. The changed permission needs a new
folder lookup, so the launch waits for it, for up to 20 seconds on a slow host. All the user sees is the ordinary
"Resolving checkout folder…" in the Folder line and "(preview pending)" in the footer, the same as when no launch is
waiting. An edit made then cancels the launch, and the launcher says so afterwards.

The waiting launch is armed in `submit_or_wait_for_preview` and settled in `settle_waiting_launch`
(`crates/gui/farhelm-gui/src/launcher/view/checkout.rs`). No drawing code reads that state. One line near Launch, such
as "Launching once the checkout folder is known", would be enough.

Confidence: confirmed from source; not run.
