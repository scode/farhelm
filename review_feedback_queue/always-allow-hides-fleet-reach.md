# Always allow from a host does not say it covers every host and template, or how to undo it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent on one machine asks for something small, such as renaming a session. The user is tired of the cards and presses
"Always allow from build-box". The help on the button reads "Stop asking about Farhelm commands from this host", which
sounds like a convenience for that one machine. From then on every agent there can stop and delete sessions on all of
the user's hosts, and change or delete launch templates, without asking.

The narrower button beside it does explain its limits. On a card about another host that button is absent, so there is
nothing to compare with. After the press the card goes as it would for a single Allow. Nothing says that a lasting
setting was turned on, and its name in the host's settings, "Run farhelm commands without asking", shares no words with
the button.

## Details

Bucket: `highest`, uncertain. One click on a routine card stores a lasting permission over the sessions of every host
and over all launch templates, and the text the user consents to does not say so. That is complete in shipped code. The
queue already keeps a standing permission the user did not mean to give in `highest`
(`approval-buttons-shift-without-pause.md`). What speaks for `high`: the user does choose "Always", the words are true
as far as they go, the setting can be turned off, and harm needs a later wrong action by an agent.

`always_allow_help` (`crates/gui/farhelm-gui/src/approvals/model.rs:1350-1362`) returns the same sentence for every card
that is not about a link. The narrow answer uses `OWN_HOST_HELP` (`model.rs:1256-1266`), which lists its actions and
says other hosts still ask. The helm stores the fleet-wide command permission for the broad answer
(`crates/farhelm-helm/src/approvals.rs:896-955`). Host settings already has the right words for it: "Agents on this host
can manage sessions on any host and edit or delete launch templates without asking"
(`crates/gui/farhelm-gui/src/hosts/settings.rs:650-654`). A successful answer posts nothing
(`approvals/answers.rs:196-214`).

A fix uses the settings sentence as the button's help and adds which switch in the host's settings turns it off. For
link cards the switches are "Open links without asking" and "Open local-network links without asking"
(`hosts/settings.rs:593-601`). A short dismissible notice after the press would help too. `R-Y3802` is a precedent: the
host dialogs' lasting answers point to the place where they can be undone. For an agent inside a sandbox or container
the broad grant reaches no further than that environment, so the new words must not claim otherwise there (see
`sandbox-card-offers-equal-grants`).

Confidence: confirmed from source for the words and the grant. What users assume from the label is a judgment.

Coverage: `R-2AJ7R` and `R-J5RH7` specify how much the setting grants and that the button turns it on. `R-M9ZA5` fixes
the labels and `R-Q0PSB` covers only the narrow button's words. None accepts leaving the reach unsaid.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
