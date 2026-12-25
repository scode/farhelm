# "Last connected" for another Farhelm shows when its connection began, not when it ended

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A desktop has been connected to a build server since Monday and is shut down on Friday. From a laptop the user adds the
same server. The question says that it is managed by another Farhelm that "was last connected 4 days ago". That line is
the main evidence for whether the other Farhelm is still in use. The user concludes that it is an old installation, or
doubts that it is the desktop they used that morning, and decides on wrong information. Hosts shows the same wrong time.

## Details

Suggested bucket: `other`. Wrong information sits in a decision that removes another Farhelm's access, but Take over can
be reversed and no work is lost.

The time is written only when a connection is admitted (`crates/farhelm-supervisor/src/service/agent_relay.rs:605-607`),
and nothing is stored when the connection ends. The refusal returns the stored value (586-591). The words are at
`crates/gui/farhelm-gui/src/hosts/add.rs:602-662` and `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:562-579`.
While the other Farhelm is connected the text is right.

Fix: also store the time when the owner's last connection ends, with an occasional update while it is connected to cover
a crash. Alternatively word it as "Its last connection started 4 days ago".

Confidence: confirmed from source.

Possible cover: R-FS03P says that the supervisor reports when that helm last connected. It specifies the value and does
not accept the misleading reading.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
