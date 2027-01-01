# An empty recipe catalog with a saved name opens on an enabled retained row instead of the unavailable explanation

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

With a saved recipe and no listed recipes, the menu opens on the saved name as a usable choice. The reason the list is
empty is a separate unavailable row.

## Details

Review report templates-1/l2 on ce7825e2a4e7f79336ac271e9b2329f8191fed0a (retains existing behavior, changes the label
and tests it)

CONTRACT/launcher-flow.md R-JWW47 requires opening on one unavailable row.
crates/gui/farhelm-gui/src/launcher/destination_rows.rs:150–166,301–320 adds the disabled explanation keyed by empty
string, then retains the nonempty selected name. components/select.rs:385–395,435 inserts an enabled option at zero.
Compare launcher/entry_tests.rs:1095–1125 checking only the named option's label and description. Check opening focus
and disabled state as well. Combine name and explanation into the one unavailable option when empty or clarify the rule
if intentional.

Additional confirmation: components/select.rs:701–716,792–806,851–864 starts on that enabled selection and closes on
Enter. launcher/destination_rows.rs:63–71 opts launchers into reselection, launcher/view/placement.rs:233–245 calls
launcher/draft.rs:1860–1868, marking even this missing recipe as explicitly chosen for Save as template. Templates
itself suppresses reselection.

Synthesis qualification: CONTRACT/launcher-flow.md:214–216,245,268–273 links the rule to an empty or unread catalog for
both providers. “With no options” could instead be read as excluding a retained name. The menu does contain exactly one
disabled row alongside the enabled one. The discrepancy concerns what gets initial focus and can be confirmed. Clarify
the retained case in both summary and detail if opening on that row is intended.

Suggested bucket: other, incorrect option state and initial highlight, no different recipe launched. Confidence:
confirmed for the behavior by source, likely for the intended scope of “no options”.

Possible cover: R-JWW47

Proposed drop: none
