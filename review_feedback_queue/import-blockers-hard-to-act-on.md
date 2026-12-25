# What blocks an import is hard to find, and the list is gone after Cancel

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with two sandbox sessions and a built recipe chooses a file to import. The question tells them to delete each one
first, then to cancel and choose the file again. It does not say where any of them is deleted. After Cancel the page
shows nothing, so they have to remember the list. A sandbox that the question calls by its long resource name is listed
in Hosts as something like 'dev sandbox · a12f'. To see the list again they must pick the file again.

## Details

`blocker_line` (`crates/gui/farhelm-gui/src/settings/transfer.rs:1086-1115`) says 'Delete the sandbox or container
<name> first.' or 'Delete the recipe <name> first: it still has built images or unfinished work.', without a place.
Sandboxes and containers are deleted from the Hosts panel or with their session, recipes in Settings under Recipes. The
line at 1022 says 'Cancel, delete these first, then choose Import configuration… again.'

The name comes from `host_display_name` in `destination_blockers`
(`crates/farhelm-helm/src/store/config_bundle.rs:3163-3190`), which without an alias is the exact resource name. A
session's sandbox is shown in Hosts as its recipe, kind and a short suffix (`R-3YMM2`).

`inspected` (line 488) returns the inspection to the question without storing a line for the page, so nothing is left
after Cancel. Only a refusal from the helm after the confirming answer leaves its reason there, and that answer is
withheld while such a blocker exists.

A fix names the place in each line ('in Hosts', 'in Settings under Recipes'), shows the Hosts label beside the exact
name, and leaves the list on the page after Cancel. Verify in `settings/transfer_tests.rs` with an inspection that holds
both kinds of blocker.

Confidence: confirmed from source. Suggested bucket: `other`; the import is refused safely and the suffix gives a clue.
Possible cover: `R-818J3` and `R-D49ES` specify withholding the answer and showing the reason, not how the user finds
the items afterwards. `R-3YMM2` keeps exact names wherever they identify the resource, which does not rule out showing
both. The queued plan `config-transfer-is-safe` rewords the closing line so that it fits a new kind of blocker, and
leaves the rest as it is.

This comes from the whole-product user-experience review. It was read from source, not run. The code was unchanged on
main when this was recorded.
