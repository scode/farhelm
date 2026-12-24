# A Clone's folder and a folder picked in Browse can launch at the same path on a different machine

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm refuses to launch into a folder from a host's history once that host entry points to a different machine,
because the same path there may hold different work. A Clone's folder and a folder picked with Browse get no such
protection. If such a launch is refused and waits behind its notice while the user accepts a new machine for that host,
reopening it and pressing Launch starts the agent in the old path on the new machine, with no warning.

## Details

Bucket: `high`. An agent starts in the same-named folder on another machine without the refusal other folders get.
Damage to work there is not established, since it needs the agent to act on it; if triage counts that step, this is
highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-form-1/f1`, `gui-launcher-form-2/f3`, `gui-launcher-form-4/f2`,
`gui-launcher-search-2/f4`, `gui-launcher-search-3/l6`, `gui-launcher-launch-1/l7`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: Closest: R-MXNY1 (CONTRACT/hosts-connection.md) lets 'An operation still in flight when
the destination changes or a new identity is adopted (an approved stop, restart, rename, create or clone, ...)' run on
the new machine. This launch is not in flight: it was refused and is sent again after the change. R-505C2 keeps the New
dialog tied to the install the user saw. R-EJQPF lists history folders and New's folder, and neither requires nor
accepts the Clone and Browse cases.

Location: `crates/gui/farhelm-gui/src/launcher/draft.rs:616`, `crates/gui/farhelm-gui/src/launcher/draft.rs:625`,
`crates/gui/farhelm-gui/src/launcher/draft.rs:554`, `crates/gui/farhelm-gui/src/launcher/entry.rs:241`,
`crates/gui/farhelm-gui/src/launcher/draft.rs:1202`

#### The missing check

open_clone (crates/gui/farhelm-gui/src/launcher/entry.rs, same_install filter) compares the source's recorded
installation with the host row only once, at opening. LaunchDraft::seeded (draft.rs:616-647) stores host id and cwd and
sets folder_install: None, folder_default: Settled. folder_moved (draft.rs:1203) returns false when folder_install is
None, so folder_installation_moved and default_moved are both false for a Clone; folder_installation_moved
(draft.rs:1216) also needs a touched folder, and a Clone's is untouched. draft_refusal (request.rs:284-294) therefore
finds nothing. create_body (request.rs, 'None =>' arm) sends the host.incarnation read at the press, so the helm's
incarnation precondition matches the new installation. For a suspended or stopped host, launch/wake.rs:123 stores
Install::of(host) when the wake starts, which is at the press; its later checks (wake.rs:75, 308, 318) catch a retarget
during the wake but not one between opening the Clone and the press. default_folder_target in view.rs includes the live
installation but only checks that a frame was presented; it tells the user nothing. The helm refuses only a missing
folder (R-YX48Z). By contrast, new_draft (entry.rs) sets folder_install for an inherited session folder.

How to verify: draft unit check: clone_of a session, then launch_refusal with the same host id and another identity
returns None.

Browse has the same gap. take_browsed (view/browse.rs:131-144) sets the picked folder through edit_folder, which clears
folder_install (draft.rs:1272-1286), although the folder was listed from one known installation. The doc on the field
(draft.rs:409-417) says a source's own folder and a folder chosen otherwise are bound to nothing, so the code looks
deliberate; it gives no reason and no rule accepts it.

The incarnation sent with the create does not help. It is read at the press, while the wire field's own doc says it is
the connection the launcher was looking at, so that a host retargeted 'after the user chose it refuses the create rather
than launching elsewhere (R-8X97J)' (crates/farhelm-proto/src/session_requests.rs:56-60).

#### The route, from source

1. Clone a session, or open New and pick a folder with Browse, and press Launch. The launcher hides.
2. Select another session. The launch is then refused, for example because the host's connection dropped while its
   machine was being replaced. come_back keeps the launcher as Waiting::User and posts the notice
   (launcher/launch.rs:1212-1243; R-1ZYR9, R-G2CDR).
3. No create is in flight any more, so hosts::launch_in_flight is false (hosts.rs:1287-1292). The user can adopt the new
   identity the host reports (hosts/remedies.rs:220-240, R-NEN0F) or edit the host's destination. Either changes the
   installation behind the same row.
4. Open the notice, or press New or Clone. open_waiting (launcher/launch.rs:1282-1302) shows the same draft, and neither
   it nor show (view.rs:208-277) rechecks where the folder came from.
5. Press Launch.

Reviewers disagreed on a second route, a host edit from another client or window while the dialog is open. The Clone
dialog blocks host dialogs in its own window, a second UI cannot arise today (R-GQR9N, R-3CSGD), and an agent's host
edit cannot change the destination (R-RFQ34). Only a change already in progress when the dialog opens is left, so rely
on the route above.

One ordering shows a related line: if the host changes while the create is still out, the launcher returns with 'Not
launched. The previous launch was refused before the host changed.' (EARLIER_SETUP_REFUSED in launch.rs). It does not
mention the folder or stop the next press.

Limits: adoption resets the host to asking before YOLO launches (R-NQMYN), so a YOLO clone asks first, though the
question does not mention the folder. A managed-checkout clone is not affected this way, because its folder comes from a
preview. A folder missing on the new machine is refused by the helm. The form shows the host and the folder.

Rules: R-YX48Z, 'A path that exists on both installations may hold different work, and the helm refuses only a missing
one. The installation binding of R-EJQPF is what guards against launching into the other installation's same-named
path.' R-8X97J, 'a row retargeted or adopted onto a different install after the session was selected falls back to the
helm's own host rather than silently aiming the create at the successor'. R-2SRFP says what a launch is shown and fenced
against has to be current.

Tests: clone_of_a_session_on_a_retargeted_host_row_falls_back_and_says_so (entry_tests.rs:575) covers a change made
before Clone opens. The retarget tests in folder_default_tests.rs:592-742 cover history folders and New.
a_folder_from_a_retargeted_installation_never_launches (request_tests.rs) has a broader name than its cases, which are
New's default and a history folder.

Fix: give a Clone the source's Install when its host is carried, and a Browse pick the Install of the host it was listed
on. An untouched Clone folder needs its own refusal, because folder_installation_moved requires a touched folder. A
folder set by a template has the same gap from a separate line (templates/apply.rs:689).

Confidence: confirmed from source for the missing check and for the route; not observed running.

Possible cover: R-MXNY1 speaks only of an operation still in flight, and this launch was refused and is sent again after
the change. R-505C2 ties the New dialog's host and recents to the install without mentioning Clone. R-EJQPF's list omits
both cases. R-DVF7R accepts only hosts without an identity.
