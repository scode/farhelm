# The YOLO switch does not say that it also decides what agents may start

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user is tired of the question before each YOLO session and chooses "Start, and don't ask again on this host", or
turns the switch on in Host settings. Both speak only of not asking the user. From then on agents, too, may ask for YOLO
sessions and command launches on that host, and with another agent permission on, those start without any card. With the
switch off, the help says that Farhelm asks about each YOLO launch, but an agent's request is refused without a
question.

## Details

The switch's help (`crates/gui/farhelm-gui/src/hosts/settings.rs:625-634`) and hover (606) speak only of launches in
general. The question's permanent answer says "Start this session and stop asking before YOLO launches on this host"
(`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:646-647`).

The rule for agents is in `crates/farhelm-helm/src/yolo_guard.rs:142-158`. With the switch on, an agent's YOLO launch or
command launch passes this check. With it off, it is refused, and the refusal tells the agent, not the user, which
switch would allow it. R-8C1PK (`CONTRACT/agent-cli-approvals.md`) specifies this.

Fix: say in the help for the off state that such launches by agents are refused. Say in the help for the on state, and
in the question's permanent answer, that agents may start them too.

Bucket: `high`. The user gives agents more authority than the text says. The agent's request still needs a card unless
another agent permission is on, so `other` is defensible.

Confidence: confirmed from source and the rule. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-KWDGS fixes the refusal's words to the agent. No rule read covers the help of the switch.
`trailing-permission-help-omits-always-allow-and-yolo-claim.md` is about other texts, the permission help in the
launcher and on session rows.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
