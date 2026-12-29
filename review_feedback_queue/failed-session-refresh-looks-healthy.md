# A connected host whose session list stops updating still looks healthy

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm can stay connected to a host and still fail to update that host's list of sessions, for example because the disk
of the user's own computer is full. The host's icon stays green and says "Connected", nothing appears in the attention
list, and the sessions keep their last statuses without the mark that an unreachable host's sessions get. An agent that
has since stopped to ask a question still reads as running. The only text that says the list is old is a line in Hosts,
which is drawn when Details is on, and Details is off by default.

## Details

Suggested bucket: `other`. The effect is bad, because a session that waits for the user keeps reading as working, but
the only ordinary trigger found is a full disk on the user's own computer, which usually shows elsewhere too.

`refresh_once` in `crates/farhelm-helm/src/manager.rs` ends the connection when a list times out (7016-7044), so that
case is visible. A list the host refuses (7046-7072) and a list the helm cannot store (7194-7235) both return
`RefreshHealth::Failed` with no end to the connection. The store writes the list in a transaction, which a full disk on
the helm's computer refuses.

Rows are marked as last known only when the host is not connected (`crates/farhelm-helm/src/aggregate.rs:220`), so these
rows look current. In the app, the host's words and tone (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, about
43-74), the rail's extra words (`crates/gui/farhelm-gui/src/session_list/host_rail/status.rs:68-102`) and the attention
list (`crates/gui/farhelm-gui/src/session_list/attention.rs:316-358`) ignore the refresh result. Only the details line
at `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:537-539` shows it: "couldn't refresh sessions (showing last known
list)".

Fix: treat a refresh that keeps failing the way a failed tunnel is treated: an amber dot, words on the icon such as
"sessions not updating", an attention row that leads to the reason, and the last-known mark on the rows. To verify,
publish a connected host with a failed refresh in a GUI test and read the icon's words, the attention list and the row
marks.

Confidence: confirmed from source for what is shown and for the two paths. The unverified premise is that an ordinary
cause persists. A full disk making this write fail is ordinary SQLite behavior and was not tested. A shipped supervisor
refuses a list only for a reply above the 8 MiB frame limit or a damaged database.

Possible cover: R-DCCV6 (`CONTRACT/global.md`) assumes a healthy local filesystem, a full disk included, on the helm's
machine and accepts the outcomes. It says nothing about a status display that stays silent, so triage may still judge
this covered. R-9Z36J says a connected, current host needs no attention row "without another warning". The queue item
`trailing-discarded-refresh-sets-refresh-health-ok.md` is about a discarded refresh recorded as good, which is a
different fault.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.

## Further evidence through 6551db14

If a host still accepts commands but cannot refresh its sessions, the Stop card continues presenting the previous
activity and tab count without saying they are last known. A user deciding whether to interrupt work has no indication
on the card that the update failed.

Review lifecycle-11/l5 at 58f15468136ee280c79563ebe6df94bccc1a3b63

Source only. crates/farhelm-helm/src/manager.rs:381-405,7586-7595,7680 and :17661-17685 establish Connected plus Failed
with retained rows. crates/farhelm-helm/src/aggregate.rs:289 marks only disconnected rows stale.
crates/farhelm-helm/src/approvals.rs:916-946 forwards that bit alone. Consequently
crates/gui/farhelm-gui/src/approvals/model.rs:939-966 omits the qualifier and region.rs:475-482 sees no freshness
change. Compare ui_channel_tests.rs:3777 onward, which only disconnects a cached host. Derive Stop freshness from the
same host snapshot's refresh health as well as connectivity and cover failure and recovery with unchanged rows.

Suggested bucket: other. An incorrect freshness indication is established. The zero guard still applies, and status does
not limit the run. Confidence: confirmed code path, likely product discrepancy because stale has a narrower meaning for
session list rows.

Possible coverage: R-9X5HR specifies the sidebar stale field based on connectivity. R-1K60C separately requires the card
to identify stale or unavailable information. No explicit acceptance of failed refresh readings as current on this card.
