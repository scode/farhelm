# Agent new-environment approval card omits sandbox size and conditional billed preparation

Reviewed commit: 73f95d5493754e46e50e5b40bb340789f10edbe7

## TLDR

When an agent requests a new Tensorlake sandbox (via `farhelm agent create --recipe`, a recipe template, or cloning a
sandbox session), the Allow/Deny approval card is the user's sole creation confirmation, yet it shows only the recipe
name and a generic billing line—never the sandbox's CPU, memory, and disk allocation or that Allow also authorizes
billed temporary snapshot preparation up to that size (borderline `highest`/`high`).

## Details

Bucket: `highest` (borderline `highest`/`high`, recorded in the higher bucket under the unattended bucketing rule in
`review_feedback_queue/.agents/trailing-review.md`, "Unattended by default"). What keeps it in `highest`: this is an
agent-initiated consent and approval boundary (`R-VC2HW`, `R-623VR`) where Allow is the sole user authorization for
billed cloud compute (up to 64 CPUs / 512 GB memory / 4096 GB disk) and temporary preparer sandboxes without disclosing
either the bound machine size or conditional preparation on the card itself. What would move it down to `high`: the
recipe itself is user-authored and named on the card, admission already refuses a size change that occurs while the card
waits, and no user data or credentials are lost.

From the trailing review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `ApprovalAction::LaunchEnvironment` carries no size or preparation scope

Reviewer record `env-create-consent/f3` (finding, log line 3); location:
`crates/farhelm-helm/src/agent_requests.rs:4844-4905`.

- Reviewed commit: `73f95d5493754e46e50e5b40bb340789f10edbe7`
- Suggested bucket: `highest` (borderline `highest`/`high`)
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `CONTRACT/agent-cli-environments.md` `R-GHTWC` (describes the older minimal card fields without
  accepting the omission of size or preparation as an accepted gap)
- Caveats: The route is established in shipped code for every agent-initiated Tensorlake sandbox launch. Admission still
  refuses a size change that occurs while the card waits (`agent_allow_refuses_a_changed_size_even_with_skip_enabled`),
  so the gap is specifically that the initial bound size and conditional preparation are never shown on the card.

In `crates/farhelm-helm/src/agent_requests.rs:4844-4850`, `launch_environment_for_agent` builds
`CreationScope::new(&recipe, place, CreationOwnership::Session, definition.size)` (with `allow_prepare: true`,
`billed: true`) and passes it into `EnvironmentConsent::AgentAllowed { scope, place_pin }` on line 4942 after Allow.
However, `ApprovalAction::LaunchEnvironment` (`crates/farhelm-proto/src/approvals.rs:256-277`) has no `size` or `scope`
field, and `launch_environment_for_agent` (`agent_requests.rs:4889-4905`) sends none to the GUI.

In `crates/gui/farhelm-gui/src/approvals/model.rs:502-543`, rendering `ApprovalAction::LaunchEnvironment` displays only
`recipe`, `place`, `provider.agent_launch_consequence()` (`crates/gui/farhelm-gui/src/environment_ui.rs:282-295`: "Allow
creates a new Tensorlake sandbox for this session. It bills while running; Suspend stops CPU and memory billing, and
deleting its last session removes the sandbox and its files."), folder/repo, title, launch, and prompt. Neither the
bound machine allocation nor conditional billed snapshot preparation is disclosed, even though `R-623VR`
(`crates/farhelm-helm/src/environment/CONTRACT.md:126-130`, added in `73f95d54`) requires admitting only the disclosed
scope and applying offered resource limits to conditional work, and `R-VC2HW` makes Allow the sole creation
confirmation.

How to verify: Inspect `crates/farhelm-helm/src/agent_requests.rs:4844-4945`,
`crates/farhelm-proto/src/approvals.rs:256-277`, `crates/gui/farhelm-gui/src/approvals/model.rs:502-543`, and
`crates/gui/farhelm-gui/src/environment_ui.rs:282-295`.

Fix: Include `scope: CreationScope` (or the applicable `RecipeSize` and work disclosure) on
`ApprovalAction::LaunchEnvironment` and render the bound size and `creation_work(&scope)` in `approvals/model.rs`
alongside the consequence.

### Provenance

Trailing code review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `env-create-consent/f3` (finding), group `env-create-consent`, findings log line 3
