# The Tensorlake settings page promises live updates that it doesn't get

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

The help on the Tensorlake page's heading says "Changes from the command line or an agent show here right away." The
page reads its settings once when it opens and doesn't follow later changes. No command line or agent command that
changes these settings was found either, so the sentence describes something that doesn't exist.

## Details

Bucket: `other`. A wrong help sentence with little practical effect.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered.

- `checkouts-page-claims-live-updates.md` is the same sentence on the Checkouts page. Its fix in the plan
  `settings-pages-keep-edits` changes only that page.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/gui/farhelm-gui/src/settings/frame.rs:156` (`has_live_choices`), used for the heading's help at `:468`

`has_live_choices` returns true for Tensorlake. But the page's values (whether an API key is saved, the SSH key, and
"Create Tensorlake sandboxes without asking") come from one read of `/api/tensorlake`. The docs in
`settings/tensorlake_key.rs` call them helm configuration that the helm does not push.

As for who can change them: the only writers found are the helm's `PUT /api/tensorlake`
(`crates/farhelm-helm/src/tensorlake/mod.rs:472`) and a configuration import, which is started from Settings and resets
the page. The `farhelm helm` command line has a command for checkout settings only, and no agent command was found.

So the sentence can mislead today only by suggesting such a command, or that the page is always current. A change made
from another window of the same helm doesn't show until Settings is opened again.

What the rules say: R-A39SS promises live updates for preference changes, by an agent or the command line included. The
Tensorlake account is helm configuration, and no rule was found that promises live updates for it.

Verify: read the help on the Tensorlake heading, and check that a change made through the helm while the page is open
doesn't show.

Fix: return false for Tensorlake in `has_live_choices`, and cover it in the test that the Checkouts fix adds or changes.
Making the page live would be more work than the sentence is worth.

Confidence: confirmed from source that the values are read once. The absence of a command is from searching the command
definitions and the callers that save this configuration. Not executed.

Possible cover: none found.
