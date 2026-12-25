# The permission words on an agent's launch card never say what the new agent may do unasked

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to start another agent in YOLO mode, which means the new agent will act without asking for permission. The
card shows an amber "YOLO" and beside it "Subject to the host's YOLO setting". A user who does not know the word learns
nothing from that, and may believe that the setting will still protect them. In fact such a card normally appears only
where the host already allows YOLO, so nothing further checks.

The other modes are no clearer. "Smart approve" is explained as "Smart approve permission mode". For a session started
from a plain command the card says "Marked as non-YOLO when launched", not verified by Farhelm, with a green shield,
although nothing has been launched yet and it is the asking agent that made the claim.

## Details

Bucket: `high`. How freely the new agent can act is the main thing the user is deciding, and people new to these modes
meet the card. The amber chip and the command are shown, so one could also argue for `other`.

`ChipKind::description` (`crates/gui/farhelm-gui/src/approvals/model.rs:1170-1183`) supplies the words, which
`permission` in `approvals/card.rs:573-622` draws beside the chip and puts in its accessible name. A restart says
"Restarting doesn't check the host's YOLO setting" (`model.rs:1073`), which also does not say what YOLO means.

The app already explains these modes well elsewhere: "YOLO: runs with approval and sandbox checks bypassed"
(`permission/words.rs:103`), "the agent asks only before actions it judges risky" and the others
(`permission/words.rs:70-85`), and "YOLO skips an agent's safety prompts" (`hosts/settings.rs:631-633`). On a host that
asks before YOLO, an agent's YOLO create is refused with no card (`R-8C1PK`, `crates/farhelm-helm/src/yolo_guard.rs`,
`check_agent_wrapper`).

A fix reuses the existing sentences, saying first what the agent may do without asking, and words the command claims as
something the requesting agent says and Farhelm has not checked.

Confidence: confirmed from source for the words. How often users misread them is a judgment.

Coverage: `R-BT402` requires the chips and `R-6FZ3Q` the agent's unchecked claim. Neither fixes these sentences.
`custom-flags-card-says-yolo` and `template-card-yolo-unwarned` are neighbours on the same subject.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
