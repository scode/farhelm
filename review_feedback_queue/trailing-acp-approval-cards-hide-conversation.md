# Agent approval cards hide the target conversation ID for Antigravity (ACP) named starts

Reviewed commit: d3fe68d45d4a568c0d24bd777a032611ca23cfa4

## TLDR

When an agent asks to start an Antigravity (ACP) session on an existing conversation, the approval card omits the
conversation ID completely and looks identical to starting a fresh session. Approving it opens the existing conversation
(and sends any initial prompt into it) without showing that target on the card. Bucket uncertain between `highest` and
`high` (`g12/f1` noted the borderline).

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### ApprovalAction launch variants omit direct-agent --conversation selectors, hiding named starts on approval cards (proto/contract side of g12 f1)

Reviewer record `g11/f2` (finding); location: crates/farhelm-proto/src/approvals.rs:181-225 (commit d3fe68d45).

**Reviewed commit**: d3fe68d45d4a568c0d24bd777a032611ca23cfa4 **Suggested bucket**: highest **Confidence**: confirmed
**TLDR**: When an agent asks to start an Antigravity (ACP) session with `--conversation <id>`, the approval card shown
to the user omits the conversation ID completely and looks identical to a fresh session, because `ApprovalAction`
carries no conversation field and direct agents pass `--conversation` over ACP rather than in argv. **Details**: Before
commit `d3fe68d45d4a568c0d24bd777a032611ca23cfa4`, every harness with `offers_named_conversation() == true` embedded the
conversation selector in `NamedConversationStart.argv`, so `launch_for_approval`
(`crates/farhelm-helm/src/agent_requests.rs:2792-2802`) surfaced it in `launch.display_command()` on the card
(`crates/gui/farhelm-gui/src/approvals/model.rs:753`). Commit `d3fe68d45` added `LaunchHarness::AntigravityAcp` with
`offers_named_conversation() == true` (`CONTRACT/agent-cli-launch.md` `R-HQ0R3`, `CONTRACT/harness-antigravity.md:61-62`
`R-JE2Q9`), whose launch carries no `{conversation}` in argv
(`crates/farhelm-proto/src/launch/CONTRACT.md:65-67,174-181` `R-CWSC0`; `crates/farhelm-helm/src/launches.rs:1145-1150`
sets `named.argv = launch.start_argv()`). However, `ApprovalAction::Launch`, `ApprovalAction::LaunchWithPrompt`, and
`ApprovalAction::LaunchWithAgentWrapper` (`crates/farhelm-proto/src/approvals.rs:181-225`) were not updated to carry the
one-time conversation selector. Consequently, `farhelm agent create --agent antigravity-acp --conversation <id>` and
`farhelm spawn --agent antigravity-acp --conversation <id>` present a card that shows only `agy acp` and never discloses
`<id>`, yet clicking Allow loads and continues that existing conversation on the target host (exposing its history to
the new session and appending to it). This violates `CONTRACT/agent-cli-approvals.md:107-108` (`R-PQBQ7`: a launch card
shows "the agent and its choices"), `CONTRACT/agent-cli-approvals.md:148` (`R-HFCDH`: approval carries out "exactly what
the card showed"), and `crates/farhelm-proto/src/approvals.rs:8-9`. Security impact (`highest`): an approval card
defines the consent boundary for agent-initiated execution (including cross-host creates); hiding the agent-controlled
`--conversation` selector lets an agent silently attach to an arbitrary existing conversation after the user approved
what looked like a fresh session. Note on wire compatibility: matching `R-1K3Z6` (`CONTRACT/agent-cli-launch.md:99-100`)
and `ApprovalAction::LaunchWithPrompt`/`LaunchWithAgentWrapper`, carrying a direct-agent named conversation on a launch
card must fail closed on older UIs (e.g. a distinct tag or required field rather than `#[serde(default)]` on `Launch`)
so an older UI cannot approve an unseen conversation ID, and the UI must render it as agent-controlled labelled data
(`R-V4DS0`). Cross-group note: this is the `farhelm-proto` and contract counterpart to
`g12-acp-type-helm-and-supervisor` `f1` and should be deduplicated with it during synthesis. **possible_cover**: none
**proposed_drop**: none

### Agent approval cards completely hide --conversation for Antigravity (ACP) named starts

Reviewer record `g12/f1` (finding); location: crates/farhelm-helm/src/launches.rs:1145-1150 (commit d3fe68d45).

**Reviewed commit**: d3fe68d45d4a568c0d24bd777a032611ca23cfa4 **Suggested bucket**: highest (borderline highest/high: an
approval card is the security and consent boundary for untrusted/prompt-injected agents; omitting the agent-controlled
`--conversation <ID>` lets an agent silently load/resume an existing conversation—exposing its prior context and, when
paired with `--prompt`, injecting a turn into and mutating that existing conversation—under a card that looks identical
to starting a brand-new session; recording the higher bucket per priority-bucket uncertainty rules) **Confidence**:
confirmed **TLDR**: When an agent asks to start an Antigravity (ACP) session on an existing conversation
(`--conversation <ID>`), the approval card shown to the user does not display the conversation ID or indicate that an
existing conversation will be resumed—it looks identical to starting a fresh session. If the user clicks Allow, Farhelm
opens the existing conversation (and sends any `--prompt` into it) without the user ever having seen or consented to
that target. **Details**:

1. For terminal agents, `launches::named_start` puts the conversation selector into `NamedConversationStart.argv` (e.g.
   `--conversation <ID>`). When an agent runs `farhelm agent create` or `farhelm spawn` with `--conversation`,
   `crates/farhelm-helm/src/agent_requests.rs:2792-2802` (`launch_for_approval`, called from `approve_launch` at
   line 2859) relies solely on copying `named.argv` into `approved_launch.start` so the approval card's `command` box
   displays the one-time selector (as also assumed in `crates/gui/farhelm-gui/src/approvals/model.rs:753`: "On a named
   start, the card's start command includes the one-time selector.").
2. In commit `d3fe68d45`, `crates/farhelm-helm/src/launches.rs:1145-1150` added a branch for
   `launch.resumable_without_cli_template()` (`AntigravityAcp`) that returns
   `NamedConversationStart { conversation: value, argv: launch.start_argv()? }`, where `argv` is just `["agy", "acp"]`
   (or with `--dangerously-skip-permissions` / wrapper prefix) and does not contain `conversation`.
3. Neither `ApprovalAction::Launch`, `LaunchWithPrompt`, nor `LaunchWithAgentWrapper`
   (`crates/farhelm-proto/src/approvals.rs:181-225`) carries a `conversation` field, and
   `crates/gui/farhelm-gui/src/approvals/model.rs:405-463, 755-781` renders only `launch` (and `prompt`). Thus, after
   `launch_for_approval`, the approval card is byte-for-byte identical to a fresh `antigravity-acp` launch, while
   `dispatch_agent_create` (`crates/farhelm-helm/src/agent_requests.rs:2306-2321`) forwards `named_start` to the
   supervisor, which opens `named_start.conversation` via ACP `session/resume` or `session/load` (verified at tip
   `c077ca07355ee7dc386d6da49e49b9c09bb02aa8` in `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1575`).
4. Violates `CONTRACT/agent-cli-approvals.md` R-PQBQ7 (a launch card shows the agent and its choices / what the approved
   action runs), R-V4DS0 (agent-controlled inputs shown as labelled data), and R-HFCDH (an approval carries out exactly
   what the card showed).
5. **How to verify**: Call `HelmAgentRequests` with `AgentVerb::Create` specifying
   `--agent antigravity-acp --conversation conv-secret` and inspect the emitted `ApprovalRequest.action` (and
   `approvals::model::facts` in the GUI): `conv-secret` appears nowhere on the card.
6. **Fix**: Carry `conversation: Option<String>` on launch approval cards (using a fail-closed approach or wire version
   bump if an older UI must not approve an unseen conversation selector, parallel to R-1K3Z6 / `LaunchWithPrompt`),
   populate it for named starts (at minimum for direct-agent launches whose selector is not in `argv`, or uniformly for
   all named starts), and render it as a labelled escaped data fact on the approval card. **possible_cover**: none
   **proposed_drop**: none

### Triage notes

`g11/f2` suggested `highest`; `g12/f1` noted borderline `highest`/`high`. Recorded in `highest` per unattended
bucket-uncertainty rules because the approval card defines the consent boundary for agent-initiated execution.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g11/f2` (finding, duplicate), group `g11-acp-type-contracts-and-proto`, findings log line 7
- `g12/f1` (finding, verified), group `g12-acp-type-helm-and-supervisor`, findings log line 2
