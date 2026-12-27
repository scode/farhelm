# The Trash dialog calls the user's own computer "this machine" where the rest of the app says "Local (this machine)"

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

The Trash dialog groups deleted checkouts by host and names the user's own computer "this machine", also on its "Delete
all on this machine" button and in the question that follows. New, the session details and the host's own tooltip call
it "Local (this machine)", so one computer has two names.

## Details

Bucket: `other`. The name is understandable and every delete goes to the host it names.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered.

- `local-host-named-two-ways.md` (`fix code`) is the same fault in Restart with, the waiting line, Rename, the
  unavailable session's card and the quick switcher, and doesn't mention the Trash.
- Its plan, `launcher-environments-explain`, names the Trash dialog under "Not built" in PR 9.
- `approval-cards-name-local-host-differently.md`, recorded together with this one, covers approval cards.
- No accepted gap, TODO.md entry or BUGS.md entry covers it.

Location: `crates/gui/farhelm-gui/src/trash.rs:437`

The snapshot takes each host's name straight from the registry, `HostText::from_host(view.name.as_str())`. The helm
names an unaliased local host "this machine", and `identity::display_name` (`hosts/identity.rs`) exists to turn that
into "Local (this machine)". Everything the Trash says about a host comes from this one field: the host's heading and
its delete button (`trash/dialog.rs:816`, `:828`), the names in the bulk question (`trash/listing.rs:246`) and the Trash
button's help while a host frees space (`listing.rs:605`).

It was carried over on purpose. The field's comment calls it "the registry's name for it, which the old dialog showed"
(`listing.rs:398`). No reason beyond that is given.

What the rules say: R-Y12FT says that other surfaces, dialogs among them, keep the display name, and R-TNNA4 gives the
local display name as "Local (this machine)" unless aliased. Both are written about the session list and the host rail,
so their reach here is my reading. R-QVWQ1 and R-ADFJ2, on the Trash itself, don't say which name to use.

Verify: `trash/dialog/tests.rs:198` and `:235` pin "this machine" for the heading and the button. Tests in
`trash/listing/tests.rs` build their hosts with that name directly, so they don't have to change.

Fix: use `identity::display_name(view)` in `trash.rs`, which has the whole registry entry at hand, and correct the
field's comment and the dialog tests.

The notifications panel does the same for the host of a notice (`rail_notices.rs:505`), which includes failed trash
cleanups. Changing both together keeps a notice and the dialog it opens alike.

Confidence: confirmed from source; not executed.

Possible cover: none found.

## Follow-up

Use the registry's local flag in both Trash and Notifications. Keep the chosen alias, otherwise show “Local (this
machine)” only for the local host. Include a remote host literally named “this machine” in the checks.
