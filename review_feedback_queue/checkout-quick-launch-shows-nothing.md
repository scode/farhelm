# A quick launch into a new checkout can show nothing for up to 20 seconds

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses a quick-launch key for a template that makes a new checkout on an SSH host that is slow to answer. No
dialog, pill or sound follows while Farhelm asks the host which folder it would use. The app looks as if it ignored the
key. A second press is ignored, and New is grey because a launch is already under way. Any key pressed meanwhile also
counts as moving on, so the session will not open by itself when it starts.

## Details

A quick launch is prepared out of sight. `launch::preparing` (`crates/gui/farhelm-gui/src/launcher/launch.rs:314-328`)
holds it with `progress: None`, under the comment "No create is out yet, so no progress pill: the preparation is the
catalog read, and then at most the host's history or a checkout preview". `submit_or_wait_for_preview`
(`launcher/view/checkout.rs:417-451`) then waits for the checkout preview, a host read that the helm bounds at 20
seconds (`within_host_read_bound` in `crates/farhelm-helm/src/sessions.rs`). The pill's own two seconds start only when
the create is sent. `launch::busy` counts the preparation, so New and the other entry points refuse during it.

Fix: start the ordinary two-second pill from the press of the shortcut.

To verify, hold the preview's answer in a quick-launch test and look for any report after two seconds.

Confidence: confirmed from source. Suggested bucket: `other`; it needs a slow host and a checkout template.

Possible cover: R-E733N counts the two seconds from the launch request, which this wait comes before, and gives no
reason for showing nothing until then. R-97RXT lets such a launch skip showing the folder and says nothing about the
wait. The plan `launch-answers-tell-the-truth` reports a preview that fails, not one that is slow.

Found by the whole-product user-experience review. Source reading only; nothing was run.

If the folder name is taken, the host is asked again for the next number, and each request may take 20 seconds.
`dispatch_tests.rs` pins that nothing shows meanwhile. A suspended host does get its own pill while it wakes. The pill
could say "Preparing checkout on buildbox". R-QSX65 and R-R42A3 say that input is not blocked during the preparation and
do not mention the missing progress. `second-template-key-ignored-during-launch.md` records what happens to the second
press.
