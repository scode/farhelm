# Several places call the user's own machine 'this machine' where the rest of the app says 'Local'

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The same computer has two names in the app. The sidebar says 'Local', and New and the session details say 'Local (this
machine)'. Restart with, the 'Restarting on …' line, Rename, the unavailable-session card and the quick switcher say
'this machine'. Typing 'local' in the quick switcher therefore does not find local sessions by host.

## Details

Bucket: `other`. A different name for the same machine and a missed search. The name is understandable and no target is
wrong.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-list-nav-3/f10`, `gui-hosts-manage-1/f9`, `gui-list-nav-3/f9`. Source and
contract analysis only, unless the text says otherwise.

Coverage check when recorded: That queue item covers one of the places, the skipped rows of the bulk environment
question. The launcher, the wait line, Rename, the unavailable card and the quick switcher with its search are not
covered. (trailing-bulk-env-skipped-rows-raw-host-name.md)

Location: `crates/gui/farhelm-gui/src/launcher/view.rs:2141`

The helm names an unaliased local host 'this machine' (`crates/farhelm-helm/src/aggregate.rs:134`) and `identity::named`
(`crates/gui/farhelm-gui/src/hosts/identity.rs:107-113`) exists to turn that into 'Local (this machine)'. These draw
`row.host_name` without it:

- `launcher/view.rs:2141`: Restart with's source host, used in the footer target and the main action's accessible name
  (target, `action_name`). Every other mode goes through `display_name` (`host_name_with_phase`, :3417).

- `session_list/bulk_environment.rs:140`, drawn at :867: the 'Skipped sessions stay marked' lines. Reached by marking a
  sandbox or container session together with an ordinary local one and choosing the bulk Suspend; the local row is
  ineligible ('This session doesn't run in its own sandbox or container.').

- `session_list/outcome.rs:380`: 'Restarting on ...' and 'Replacing on ...' once a wait passes two seconds. Its docs say
  the host is 'as the helm names it', so this one is deliberate wording, though it differs from the summary card for the
  same session.

- `session_list/rename.rs:708`: the host:path line in Rename.

`session_pane/unavailable.rs:184` also passes the raw name, and documents that as the old card's behavior.

Rules: R-TNNA4 (`CONTRACT/hosts-ui.md`) 'The local display name is `Local (this machine)` unless aliased'; R-Y12FT
(`CONTRACT/session-status-row.md`) says dialogs, details and tooltips keep the display name.

Tests: `bulk_environment_tests.rs` has a skipped local shell row, but I found no assertion on its host name; I found
none on the Restart with host words.

Fix: pass these through `identity::named` with the registry's locality, as `bulk.rs:357` does.

Reviewer's suggested bucket: other. The name is understandable and no target is wrong.

Confidence: confirmed by source; not executed.

Possible cover: `trailing-bulk-env-skipped-rows-raw-host-name.md` in the queue covers the `bulk_environment.rs` place
only. The same wait line also shows an internal resource name for sandbox and container sessions, a separate finding of
this review. R-TNNA4's text is about avatars, so its reach to these surfaces is my reading.

**The quick switcher.** `result_row` draws `row.host_name` as the helm sent it (`session_list/quick_switcher.rs:1587`,
:1602-1607), and ranked matches the same raw value (:347). So with an unaliased local host, Cmd+K and local finds none
of its sessions by host, only those whose title or folder happens to match. R-0380F gives Local as the short name, and
in the launcher's search R-1BKS4 makes host:local pick this host. R-KBCWJ says only 'host:path'. No test covers it: the
switcher goldens stage `host_name` 'Local' (`goldens/session_list.rs`, `switcher_rows`), a value the helm sends only as
an alias, so the pictures hide the difference. Fix: draw and match the display name from `identity::named`, with
locality from the registry as the summary card does.

**Places that already use the helper:** `session_list/summary.rs:201`, `session_list/bulk.rs:357` and
`session_pane/details.rs:286`. The sidebar row and rail show 'Local' through `short_name`. So the ordinary bulk question
and the environment bulk question word the same host differently.

**Not checked:** approval cards (`approvals/region.rs:548`, `model.rs`) also show the raw name; whether that is
deliberate is open. The unavailable card draws it at `session_pane/unavailable.rs:223`. R-FP9RZ
(`crates/farhelm-helm/src/manager/CONTRACT.md`) concerns the helm's one name for a host, not the GUI's local wording.
