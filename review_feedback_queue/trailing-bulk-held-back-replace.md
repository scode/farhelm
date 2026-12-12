# Bulk Restart/Replace can include a row held back on screen

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

Bulk Restart/Replace can delete a session shown as excluded if its sandbox reconnects before the click takes effect.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

This differs from the undrained report case in the existing bulk item. The displayed exclusion here comes from the state
of the host, even with a settled Resume decision.

Reviewer `picker/p3`, log line 43, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/gui/farhelm-gui/src/session_list/bulk.rs:592-596,612-615,1213-1234`

A mixed selection includes an eligible row and an ended, supported non-resumable session in a suspended or changing
sandbox. The latter gets Ok(Replace) plus held_back (bulk.rs:454-469,592-596, environment.rs:163-170). The former
enables the whole button (612-615). A registry update to Connected before the next redraw leaves the previous pointer
listener eligible (marking.rs:788-812,1205-1229 and prompt.rs:1222-1255). The mixed Delete test source at
session_list/bulk_tests.rs:1429-1471 explicitly models this ordering. bulk_start:1213-1234 ignores held_back and checks
only the live registry. changed_since_press:706-717 accepts an unchanged ended row, then 741-752 sends Replace.
crates/farhelm-helm/src/sessions.rs:4843,4877,5067-5074 routes to the now connected host and deletes the old session
after successful creation, consistent with R-9XTR3. With skip confirmations enabled the original guard can even allow
the loss of running tabs. Carry the frozen/deleting reason through admission, applying live vetoes as well, as
bulk.rs:892-904 does.

Check mixed targets with a registry update before pointer dispatch, both confirmation preferences. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: assume no UI host registry write in flight
(session_list/menu.rs:848-851,886-903 and hosts.rs:1189-1194). A provider-side sandbox resume need not be a GUI
operation. crates/farhelm-helm/src/manager.rs:16021-16055,16096-16102 test source specifies that a probe observes the
running sandbox and reconnects without a user command in Farhelm. A direct registry change from suspended to connected
is not required if updates coalesce before presentation. session_list/environment.rs:161-178 treats even Connecting as
no longer frozen. Actual deletion requires a routable host by the time the helm handles Replace. No automatic Farhelm
resume is assumed. session_list/bulk_start_tests.rs:463-483 covers a still-frozen host, not this transition. For skipped
confirmations see session_list/delete.rs:79-94 on AgentEnded with open tabs.

**tldr** — Restart/Replace can delete a marked session that was unavailable on screen if its sandbox reconnects just
before the click is handled. With confirmations skipped it can also close the session’s live terminals.

**bucket** — highest

**confidence** — confirmed

**possible cover** — Pre-existing in the touched dispatch path (parent session_list/bulk.rs:575-576,1185-1201), included
under explicit shown-action instruction. No queue searches.

**proposed drop** — false

**basis** — crates/gui/farhelm-gui/src/prompt/CONTRACT.md:154-159 R-DT3YT requires drawn ‘parts of the environment’s
state that determine the command’. R-2TZ5M permits live vetoes only. CONTRACT/session-list.md:517-521 R-QJK5S ‘A session
whose environment is being deleted, suspended, stopped or changing is left out with a line saying so.’
CONTRACT/destructive-consent.md:160-168 R-CR7XB ‘with consent from the state shown by that render’. R-5NHH8 does not
waive explicit guards (R-YT23K). CONTRACT/environments-sandbox-sessions.md:417-419,473-479,752-755 R-4TF9J, R-9XTR3,
R-HE14H and CONTRACT/session-list.md:505-526 R-HEN3Y, R-QJK5S distinguish a permitted tab stop on an eligible row from a
withheld environment row.

**caveats** — Source only, no execution. Requires a pre-redraw pointer press, not a key after a new draw. No new
eligibility for Cursor itself, which is protected by NeedsEdit. Session loss, not deletion of the sandbox.
