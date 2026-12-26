# Checks for the lead spec reviewer

The lead (the only reviewer on an unsharded review) checks the change as a whole in addition to its own rules. Do these
checks alongside `.agents/spec-compliance-review.md`, "Fan-out over shards". The verdicts, disagreements, approval rules
and outcome tags there apply throughout.

## Looking for what routing missed

Before judging anything, look for rules outside the routed set:

- for each effect the change has (or the plan intends), name the product action or boundary it affects and trace it
  through callers, consumers and participants far enough to find the rules that govern it; use the map to check the
  product parts and shared contracts that plausibly cover it, whether or not any name or citation matches;
- grep the touched files and their tests for cited rule IDs, and check each one that is not in the routed set;
- run `scripts/spec-for --part <part>` for every product part whose scope covers the change but which was not routed (at
  planning too, independently of the parts the planner chose);
- grep the spec tree for the names the change adds, renames or changes the meaning of;
- check the routing edge of each affected module on its own: a rule that one module, `--part` or a trigger brought into
  this review may still be missing from another affected module's manifest.

Record which searches were run and what they found.

## Checks beyond the verdicts

**Co-change prompt.** If the diff changes a crate's `pub` items, protocol types or messages in `farhelm-proto`, a
database schema or migration, the CLI surface (commands, flags, output agents parse), or an installer or updater layout,
and edits no contract of the module that owns the changed item nor a part or shared contract describing it, say
explicitly whether a contract changed. "No contract changed because ..." is a fine answer; silence is not.

**Comment scope.** Comments and docstrings explain the code they sit on, including its mechanism and local rationale.
They do not carry the spec's authority and must not re-specify another module's contract or restate cross-cutting rules;
they cite the rule ID instead. Flag new or changed comments that do either by naming the external or cross-cutting claim
and its owning rule ID. Keep local explanations of why the code orders or structures operations; replace a duplicated
guarantee with a citation and the local consequence. A comment exposing a disagreement between code and contract goes
through "Disagreements" rather than being silently deleted.

**Path-independent concerns.** Rules about patterns rather than places cannot be routed by path. Answer each concern
trigger in the root INTERNALS by its rule ID (they are the authority), and also the checklist below, each against the
change with a short reason: yes (name the contract you opened, and inspect it even if no automatic trigger fired), no,
or unknown when the plan leaves the effect open (a material unknown becomes a plan question or an explicit
prerequisite). When a yes was not caught by a trigger or a manifest edge, say whether a manifest edge or a reliable
trigger would have caught it; a semantic change no path or pattern can recognize needs neither.

- Does it change what an older or newer component sees: a wire message, a protocol version, a persisted row or file
  format, a field's meaning or default? If a snapshot fixture pins the format, did it change with it?
- Does it change what survives a restart of the helm, the supervisor or the desktop app, or what a running session needs
  after an update?
- Does it change the installer's or updater's layout, the Mac bundle, or what the release site serves?
- Does it change the CLI surface agents are taught, or what an agent sees in its terminal?
- Does it add an outbound connection, a credential flow, a trust decision or a destructive action?
- Does it add a per-harness or per-provider branch outside the places `AGENTS.md`, "Code rules", names?

**At landing**, route what main gained (`scripts/spec-for --diff <pre-rebase base>..<rebased base>`) and the round's
other plans' ranges, and besides reviewing the rebased plan, check the rule and routing changes in those ranges that
intersect this plan's effects or the rules it relies on. Name the originating range in each such finding. The general
cross-plan review stays with the landing round; do not repeat it.
