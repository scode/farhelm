# The guide's "After a reboot" section leaves out remote Macs, the hosts that need action

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A remote Mac reboots and stays unreachable. The user opens the guide and reads "After a reboot". It says that remote
Linux hosts come back by themselves and that local sessions return when Farhelm is opened. It says nothing about a
remote Mac. The step that brings it back, choosing Update in the host's menu, is written only on the page about adding a
host, which the user read once, weeks earlier.

## Details

Suggested bucket: `other`. It is a gap in the guide with a small fix, though the guide is where a user looks after the
app's own advice fails.

The section is `website/src/content/docs/docs/using/stop-restart-resume.mdx:179-187`. The only page with the step is
`website/src/content/docs/docs/get-started/add-a-remote-host.mdx:71`. "Update a host" in
`website/src/content/docs/docs/using/manage-hosts.mdx:93-111` describes Update only as moving to a newer version.

Fix: add one sentence to "After a reboot", for example "On a remote Mac, open the host's menu in Hosts and choose Update
to start Farhelm again", and mention it under "Update a host". Regular code changes do not edit these pages, so this
needs a docs task or a note in `website/docs-notes.d/`.

Confidence: confirmed by reading the pages.

Possible cover: R-N565P and R-6CS4N state the behavior and do not speak of the guide. The app's own wrong advice in this
state is a separate item from the same review.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
