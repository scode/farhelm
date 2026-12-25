# The "can no longer verify updates" warning stays when the waiting update was withdrawn

Reviewed commit: 938d65a9637a02e21af0f13df8500d18aa3c87ba

## TLDR

The Mac app warns that it can no longer verify updates and must be reinstalled. If the update already waiting for a
restart is then withdrawn, that warning stays even after a check finds nothing newer to install. The user is given a
reason for reinstalling that no longer holds, beside the correct warning about the withdrawn update.

## Details

Bucket: `other`. It takes a release that can't be verified and a withdrawal, and little is lost: the withdrawn update
asks for a reinstall by hand anyway.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered. `reinstall-warning-survives-automatic-check.md` is the same stale warning
with a waiting update that was not withdrawn. The plan `app-updates-keep-choices` fixes that one and leaves the
withdrawn case out by name. The TODO.md entry "Restore automatic recovery from a withdrawn waiting update" is about
replacing the withdrawn update, not about this warning. No BUGS.md entry covers it.

Location: `crates/farhelm-desktop/src/updater.rs:1174`

When the installed version is newer than the running one and withdrawn, `check_and_install` sets `refusal` (line 1155)
without looking at what `/latest` names, and returns `CheckResult::Withdrawn` at line 1174. The block that finds nothing
newer and clears the warning (`set_needs_reinstall(None)`, line 1186) comes after that. This holds for automatic checks
and for the user's own.

A route: 1.0 runs and 1.1 waits for a restart. The user asks for a check, and `/latest` names 1.2, which doesn't verify,
so the warning is set (line 1224). The publisher moves `/latest` back to 1.1 or earlier and withdraws 1.1. Every later
check stops at line 1174. The warning stays until the app is relaunched or the installed version changes.

The readout then shows both texts: "Farhelm can no longer verify updates, so automatic updates are disabled.", and that
the installed update was withdrawn and needs a reinstall by hand (`readout`, lines 547-598).

What the rules say: R-VJ0SC (`CONTRACT/app-updates.md`): "The warning stays while the app runs, until a later check
verifies and installs or finds nothing newer, or a newer Farhelm is installed some other way." R-B4A43
(`crates/farhelm-desktop/src/updater/CONTRACT.md`) says the same. Neither makes an exception for a withdrawn update. If
`/latest` still names something newer, the warning is right to stay, since nothing has verified.

Verify: in an updater test, set the warning with an unverifiable 1.2.0 while 1.1.0 waits, then withdraw 1.1.0, make
1.1.0 the latest, and run a check. `withdrawn_waits_refuse_every_automatic_and_manual_replacement` starts without the
warning, so it doesn't cover this.

Fix: before returning the withdrawal, clear the warning when `/latest` is not newer than the installed version. Nothing
may be installed on that path (R-DCHSH). About a line of code and a test. The alternative is to say in R-VJ0SC that a
withdrawn waiting update keeps the warning.

Confidence: confirmed from source; not reproduced.

Possible cover: none found.
