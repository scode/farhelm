# History: crates/farhelm-helm/src/agent_requests

Read before changing or removing a cited rule; nothing here is a current rule.

## Template writes

- 2026-12-24 (R-CRWGR): the maintainer approved refusing an edit's resume command without a YOLO answer before any card
  (R-HC4R4). Until then only `--command` needed one. Source: the triage outcome
  `template-resume-edit-keeps-yolo-answer.md` and the `approval-cards-tell-everything` plan.
- 2026-12-26 (R-3YGV0, R-CRWGR): the `template-validation-and-stacking` plan gave an edit its own flags for fields to
  remove because null already means reset. Clearing the last agent setting on a template with no stored launch kind
  could otherwise hide a switch to Command. The helm checks that switch against the stored choices, then checks the
  values that would go on the card.
- 2026-12-26 (R-CRWGR): the maintainer approved applying the edit's YOLO check to new templates in the
  `template-validation-and-stacking` plan. A template with only a resume command can supply the command that Restart
  runs, so the helm requires an answer before asking for approval.

## Keyed agent creates

- undated (R-0Z7AZ, R-1F0W7, R-1ZFG0, R-791W0, R-9XRNS, R-A0RYG, R-AWEB0, R-EXKJD, R-SCFE9, R-SGV7M, R-Y4BD2): helm
  schema 39 kept each keyed create's first resolution (`agent_create_bindings`, for 30 days) to spare retries from
  template edits; schema 42 drops that table, and the 38→39 step no longer creates it; source: I0879.11.

## Sandbox sessions

- undated (R-C1G84): agent requests from sandbox sessions once had a supervisor policy and membership protocol of their
  own, since removed; a protocol bump for the shared template encoding is unrelated to it; source: I0666.5.

## The dormant running-agent prompt design

The product design kept for the switched-off `farhelm agent prompt` (R-JWP00 refuses it today). A re-enable restores it
together with the dormant helm path (R-H5FSH, R-JPYRV, R-4WWN3, R-04TZ5, R-VH0PT).

- undated (R-H5FSH, R-JWP00): `farhelm agent prompt --session <id> --prompt TEXT` sends a message to another session's
  running Claude or Codex agent on any host; `--prompt-file PATH` supplies the same message from a UTF-8 file (`-` reads
  stdin); exactly one source is required; source: P0475.1.
- undated (R-H5FSH): the initial-prompt rule applies again at the owning supervisor: at most 64 KiB, newline and tab
  allowed, other control characters refused; the command line, helm and owning supervisor refuse a message that is empty
  after trimming whitespace, and accepted messages keep their literal whitespace; source: P0475.2.
- undated (R-H5FSH): `farhelm agent prompt` refuses a self target; source: P0475.3.
- undated (R-H5FSH, R-VH0PT): the verb holds the asking session's one-change-at-a-time fence and asks through the
  ordinary command approval card unless the asking host's commands-without-asking setting is on; the YOLO launch rule
  does not apply because it starts no agent; source: P0475.4.
- undated (R-04TZ5): the prompt card names both sessions and hosts, shows the full escaped message as labelled data, and
  shows the target's permission shield by the session list's rules, including observed permission bypass; it says when
  the target session is open in the window; the shield and that notice are snapshots and may change while the card
  waits; source: P0476.1.
- undated (R-H5FSH): approval authorizes sending even when a user is typing there: the message may mix with or follow
  text already in the agent's composer; source: P0476.2.
- undated (R-H5FSH): at handling time the owning supervisor requires a live agent reading idle or running and a terminal
  with bracketed paste enabled, judged from its latest status sample, so a question that appears within about one
  sampling interval before delivery can still receive the message (an accepted gap of the design); source: P0477.1.
- undated (R-H5FSH): waiting, unknown, starting, stopped or exited agents, and every agent other than Claude or Codex,
  are refused with the reason named; source: P0477.2.
- undated (R-H5FSH): a supported request sends one bracketed paste followed by a separate submit key, Claude Enter and
  Codex Tab, each at idle and while working; the agent owns queueing while busy; source: P0477.3.
- undated (R-H5FSH): vendor observation: the checked Claude 2.1.302 and Codex 0.163.0 queue the pasted message after the
  current turn, and Claude's editor expands pasted tabs to spaces; source: P0477.4.
- undated (R-H5FSH): success means the agent's terminal took the paste and submit (its terminal host wrote them to the
  agent's terminal), not that the agent started or finished the work; source: P0477.5.
- undated (R-H5FSH): there is no idempotency key: a retry sends the message again, and a failed delivery may have sent
  part or all of the input and is no proof that nothing arrived; source: P0477.6.
- undated (R-H5FSH): agent instructions explain these limits and treat cross-agent messages as untrusted input, with no
  secrets sent through this channel; source: P0477.7.

## Decisions

- 2026-12-27 (R-Q6W9B): The `direct-agent-codex` plan (decision 2) required a window that cannot show the spending
  warning to refuse the card. Adding a field to the existing named launch or Restart card would have let an older window
  ignore the warning.

- 2026-12-08 (R-4M20R): decided on the maintainer's behalf that a clone of an environment session carries the source's
  repository intent and starts in the new environment's home or its own checkout, and that clone's existing-directory
  behavior covers ordinary hosts only, settling the open question between P0525.5, I0627.3 (the clone targets the
  source's recipe and place with its launch and repository intent) and P0168.9 (clone keeps its existing-directory
  behavior, unqualified); source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question
  needing no product judgment
- 2026-12-12 (R-Y95TV): the `grok-build` plan added a second launch type with the same Grok integration kind. The kind
  alone could no longer tell an agent which launch the session used. Keeping `grok` for rows with only a kind avoids
  presenting an earlier session as a unified one.
- 2026-12-23 (R-YMBBX): removed with session parent tracking. A spawn named its parent, and the helm refused any but the
  asking session. The delete fence the rule also described is R-MZC01's and stays; source: maintainer decision
  2026-12-23, planning of the `remove-session-parent-tracking` plan

- 2026-12-31 (R-Y95TV): In the planning answers for `agent-session-launch-settings`, the maintainer chose the recorded
  launch type for the agent label. The integration alone lost the distinction between OpenCode, Bash, Zsh and Cursor,
  calling all four `custom`. The maintainer also approved listing saved launch settings separately. An agent describing
  a new launch needs to know when it would drop a wrapper or custom permission flags. It can see that those are set
  without seeing their words.

retired: R-YMBBX

## New-environment approval cards

- 2026-12-22 (R-XRQAT): the maintainer chose one new kind tag, `launch_environment_v2`, for every new-environment card.
  The first tag, `launch_environment`, named the recipe and the place but not the size or the billed preparation, and a
  window that knew it would have ignored a scope added to it. No card is sent under the old tag any more; source: triage
  outcome `trailing-agent-launch-env-card-omits-size-and-prepare.md` and the planning questions of the
  `agent-launch-env-card-size-prepare` plan
