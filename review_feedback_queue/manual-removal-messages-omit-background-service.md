# The installer and `farhelm uninstall` give manual removal steps that leave out the background service

Reviewed commit: 5fb7c4acd1cc918b52ef17057b21a7127ee8b30c

## TLDR

When Farhelm can't be updated or uninstalled the normal way, it tells the user which files to delete by hand. It says to
quit Farhelm first, but not that a background part of Farhelm keeps running after the app quits. A user who follows the
steps deletes the app while that part is still running.

## Details

Bucket: `other`. This is incomplete advice in two rare refusals. What goes wrong afterwards is not established; see
Confidence.

Found while planning the triage outcomes at `5fb7c4acd1cc918b52ef17057b21a7127ee8b30c` and recorded at the maintainer's
request on 2026-12-24. Source and contract reading only; nothing was executed.

Coverage check when recorded: not covered. `manual-reinstall-reuses-old-supervisor.md` is the same omission in the
documentation. The plan `host-updates-land-safely` fixes that in `docs/install_uninstall.md` and leaves a note for the
website, and says that the installer's refusal text and `farhelm uninstall`'s keep their manual steps. No accepted gap,
TODO.md entry or BUGS.md entry covers the messages.

Location: `crates/farhelm-supervisor/src/installation/install.rs:612`

Two messages have the gap:

- The installer, when the installed version is too old to update or its record can't be read (`install.rs:612-642`). It
  says to stop local sessions, quit Farhelm and run `farhelm uninstall`, and "If uninstall is unavailable, cannot start,
  or leaves the app", to remove the app and the two links by hand. It ends with "stop manually started Farhelm processes
  before removal". The background supervisor was started by the app, not by the user, so that line doesn't point at it.
- `farhelm uninstall`, when the installation is on a volume where files can't be locked
  (`crates/farhelm/src/uninstall/locks.rs:176`). It says to "quit it and everything started from it", then delete the
  app and the link. This comes before uninstall has stopped the app's supervisor, and "everything started from it" is
  the only hint that something is left running.

A third message has nearly the same words but not the gap. When locking one version's program fails
(`crates/farhelm/src/uninstall.rs:275`), uninstall has already stopped the app's supervisor.

R-QG9WJ (`CONTRACT/durability-and-upgrades.md`) says the local supervisor keeps running after the app quits, and R-3A4GF
says "Quitting the app or the supervisor alone is not enough". Neither rule prescribes these messages, so this is
missing advice, not a broken rule.

Verify: read the messages above. `scripts/test-install-sh.sh` checks for the words "uninstall is unavailable", so an
edit has to keep them.

Fix: add one line before the deletion step in both messages, saying that Farhelm's background service keeps running
after the app quits and how to end it. Use the same method the documentation gets from `host-updates-land-safely`, which
is to restart the Mac without opening Farhelm again. The new wording needs the user-facing text review.

Confidence: the messages and their order against stopping the supervisor are confirmed from source; not executed.
Whether a reinstalled app then really picks up the old supervisor is unresolved (see
`manual-reinstall-reuses-old-supervisor.md` in `TRIAGE_OUTCOMES_ARCHIVE.md`) and needs a Mac to check.

Possible cover: none found.
