# Templates that switch away from an agent and back can raise its permission to YOLO unwarned

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In New the user has Goose set to Approve and applies two templates in one press, one that picks Codex and one that picks
Goose. The form ends on Goose with YOLO, and the red banner that warns about a more dangerous permission does not
appear. Making the same two switches by hand shows it.

## Details

Bucket: `high`. A warning about a switch to YOLO is missing, so a user can launch with fewer safeguards than they chose.
The permission control does show YOLO, and the helm is expected to ask before a YOLO launch on a host not set to allow
it (not traced for this route). Unsure between `high` and `other`; the higher was taken because the missing text is a
safety warning.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-1/f7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-4XYRN` and `R-5RZZ4` were read and neither accepts it. `R-5RZZ4`'s first-agent
exception does not apply, since an agent was already chosen.

Location: `crates/gui/farhelm-gui/src/templates/apply.rs:233`

apply compares the draft after the batch's last agent switch with the draft before the batch
(templates/apply.rs:233-239). LaunchDraft::escalation_since returns None when both have the same agent type
(launcher/draft.rs:1076), before it compares permissions. The intermediate switches' own banner answers are discarded,
since replay reads only edit.notice from choose_harness.

The permission changes on the way: Goose Approve to Codex, which does not offer Approve, falls back to Codex's default
Guarded; Codex to Goose drops Guarded because it is the source's default (farhelm-proto/src/launcher.rs:175-182) and
takes Goose's default, YOLO (farhelm-proto/src/launch.rs, omitted_permission and offers_permission). OMP on Approve
through Codex or Pi ends on Guarded, a smaller step up. Agents whose safest mode is their default are not affected:
Codex on Guarded through Pi comes back to Guarded.

The notice: the last switch says 'Permissions switched to YOLO (this agent's default) because the previous mode isn't
available.' When the same template names a model Goose lists or a custom one, the model edit replaces that notice with
its own empty one (apply.rs, replay step 3).

By hand: each switch is judged against the draft just before it (draft.rs:887), so both raise the banner.

Rules: R-4XYRN says the batch compares 'the draft right after the batch's last agent switch against the draft from
before the batch', with no exception for returning to the same agent; here that comparison is Approve to YOLO. R-2456G
requires the banner when a switch automatically makes the shown permission more dangerous. R-DSP39 says a template has
the same effects as the edits by hand.

Tests: a_batch_reports_any_switch_and_leaves_an_untouched_notice switches Codex to Claude and back but starts on Guarded
and does not check the banner. No test returns to an agent from a safer choice.

Verify by reading the lines above.

Fix: judge the batch without the same-agent shortcut when some step changed the agent, or let apply ask for the
permission comparison directly.

Confidence: confirmed from source; not executed.

Possible cover: R-4XYRN and R-5RZZ4 were read; neither accepts it. The first-agent exception in R-5RZZ4 does not apply,
since an agent was chosen.
