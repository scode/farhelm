# One click on Adopt removes a host's listed sessions and settings, and nothing says the sessions go

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a host answers with a different Farhelm ID, because it was reinstalled or because its address now reaches another
machine, the session card and Hosts tell the user to choose Adopt. The menu item reads "Accept identity" followed by the
ID, and one click carries it out with no question. All sessions Farhelm listed for the old installation disappear from
the list, the open one included. The host's credential choices, outbound tunnels and permissions are cleared as well.
The advice names the settings but never the sessions, so it reads as a complete list. If the address had been recycled,
the right step was to correct the address, and the user has now lost the names and folders of sessions that may still be
running on the old machine.

## Details

Suggested bucket: `highest`, borderline. One click with no question permanently deletes the outbound tunnels the user
typed in, the credential choices and the host's list of sessions, and the text that lists what is lost leaves the
sessions out. Tunnel mappings are not something a user recreates in a moment. The queue kept a one-click loss of this
kind in `highest` until it was fixed (`credential-delete-asks-nothing.md`). It is uncertain whether these settings and
the list of sessions count as user-owned work. If they do not, this is `high`: the lost settings can be entered again,
the named credentials stay in the catalog, and the sessions themselves are not touched on the old machine.

The menu item is at `crates/gui/farhelm-gui/src/hosts/menu.rs:372-402`. Its visible description is only the ID; the
settings loss is in hover help. The remedy sentence is at `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:713-716`
and is drawn in Hosts only with the row's details open, and on the unavailable session card. Both list permissions,
credentials and tunnels. The click sends the request directly (`crates/gui/farhelm-gui/src/hosts/remedies.rs:195-203`);
the module docs at 9-14 say "No question. Neither asks first".

`adopt_identity` (`crates/farhelm-helm/src/store.rs:10206-10307`) resets the permissions, the credential choices and the
tunnels (10266-10275), deletes every cached session row of the host (10276) and purges its launch, folder and create
history (10282-10299), all in one transaction. Since pull request 6156 it also takes the host out of the container
templates that name it and forgets its recent container setups, and the texts don't say that either. The website's
`website/src/content/docs/docs/using/manage-hosts.mdx`, "Host settings", has the same omission, while its text about
Remove does mention the last-known sessions. Removing a host asks by default.

Fix: ask before adopting, starting on Cancel, and name what will go: the number of listed sessions, and the credentials,
tunnels and permissions if any are set. Say when each choice is right: adopt after a reinstall, correct the address if
this is a different machine. Add the sessions to the remedy, the help and the website page. To verify, compare those
texts with the statements in `adopt_identity`.

Confidence: confirmed from source for the missing question, the wording and the deletions. Whether adding the old
machine again brings its sessions back into the list was not followed.

Possible cover: R-NQMYN lists the resets and R-VDHBP says a reinstalled host comes without its old sessions. R-NEN0F
specifies the choice. None accepts leaving the sessions out or acting without a question.
`menu-help-never-reaches-screen-readers.md` records that the Adopt consequences reach only hover users. The plan
`host-settings-keep-edits` changes the advice by kind of host and keeps today's words for SSH hosts.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
