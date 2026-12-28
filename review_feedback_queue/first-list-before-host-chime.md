# A newly added host can chime on its first list when sessions arrive before its host row

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Adding a host whose session was already waiting can still play a waiting sound for old news.

## Details

### Source from `notifications/l3`

Change under review: ed1dbf9acd0ffa090095930a7af2792e045254ca

Location: `crates/gui/farhelm-gui/src/sounds/owner.rs:156`

Source only. crates/farhelm-helm/src/hosts.rs:1025–1044 registers an actor. If the channel is busy finishing a previous
read, the actor can already have cached its first list (manager.rs:7425–7439) by the next refresh.
ui_channel.rs:245–258,835–859,1105–1111 sends separate messages with Sessions first.
crates/gui/farhelm-gui/src/session.rs:289–293 applies each separately. If observed before Hosts arrives,
sounds/owner.rs:154–177 only silences IDs already present in Hosts. sounds/rules.rs:250–260 treats an absent-to-waiting
transition as news. An inactive window and unchanged sidebar suffice. Verify by tracing this ordering through the
existing first_list helper in sounds/owner/tests.rs, which instead starts with the host already present. Silence all
hosts without a successful baseline, including missing host rows, and provide hosts in fixtures. Synthesis confirms why
activity order and late mute do not eliminate this case. crates/gui/farhelm-gui/src/session.rs:181–182,289–293 and
store.rs:51–54 allow a separate observer update for each message. sounds/rules.rs:117–125,250–260,274–288 enables
Waiting by default and applies the mute check to TurnFinished. No change of activity rank is required.

Suggested bucket: other, one false sound on a particular ordering. Confidence: confirmed from source,
scheduling-dependent.

Possible cover: R-J5VZS CONTRACT/notifications-alerts.md:149–165 accepts success ahead of statuses during collection
reads or creation. Here statuses arrive first, with no host row and no concurrent creation required.

Proposed drop: none
