# The help for running commands without asking names one exception and leaves out the others

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user is tired of cards and turns on "Run farhelm commands without asking" for a host. The help now says "Host
changes always require your approval" and names no other exception. They leave an agent to work and step away. The agent
asks for a session in a new sandbox, or edits a template that has a wrapper command, and a card waits anyway. Nothing on
it says why it asks although the setting is on. If nobody answers within nine minutes, it is refused.

## Details

Bucket: `other`. Asking is the safe result, and the card can still be answered.

The helm skips the card only for actions that do not need a direct Allow
(`crates/farhelm-helm/src/approvals.rs:470-507`). Host changes, a wrapper the agent chose, a template write that leaves
a wrapper, and every new sandbox or container do need one (`R-H87KX`, `R-XBBYS`, `R-4DZPF`). The switch's help names
only the first (`crates/gui/farhelm-gui/src/hosts/settings.rs:650-654`). It also does not say that YOLO and plain
command launches are refused outright while the host asks before YOLO.

On the cards, `notes` (`crates/gui/farhelm-gui/src/approvals/model.rs:1202-1226`) explains host changes and an agent's
wrapper in a launch. It has nothing for a new environment or for a template that keeps a wrapper. The website lists all
the exceptions.

A fix names the exceptions in the switch's help and gives those two cards a note like the others.

Confidence: confirmed from source.

Coverage: the three rules above require the cards, with reasons for asking. None covers the help text.
`trailing-host-own-sessions-help-contradicts-commands.md` in the queue is about the help of the narrower switch in the
same function, so fix the two together.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
