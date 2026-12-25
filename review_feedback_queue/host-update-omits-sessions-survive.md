# Update never says that running sessions on the host survive it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Agents are working on a host that has an update. Hovering Update says which versions are involved and 'click to update'.
Nothing says what happens to the running sessions, and there is no question to read first. The steps include 'Restart
the supervisor', which looks like bad news. A careful user puts the update off or stops the agents first, for nothing.
Farhelm's own update and Remove both say that sessions keep running.

## Details

The hover is built in `crates/gui/farhelm-gui/src/hosts/update.rs` (about 318 to 355), the menu text in
`crates/gui/farhelm-gui/src/hosts/offers.rs`, and the help for Update all, Always update and the automatic setting in
`crates/gui/farhelm-gui/src/session_list/attention.rs`, `crates/gui/farhelm-gui/src/hosts.rs:640` and
`crates/gui/farhelm-gui/src/settings/choices.rs`. None mentions sessions. The website's page on managing hosts does.

Sessions do survive (R-5519D, R-GP8GQ). Verify: read the texts. Fix: add 'Running sessions keep running' to the Update
help and to the setting's help.

Suggested bucket: `other`, because nothing goes wrong; the user only lacks a reassurance.

Confidence: Confirmed from source.

Possible cover: R-B6TC1 lists what the hover names and does not mention sessions.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
