# History: crates/farhelm/src/agent

Read before changing or removing a cited rule; nothing here is a current rule.

## What agents were taught

- 2026-12-27 (R-K9R36): The `direct-agent-codex` plan (decision 2) kept permission to stop the current run separate from
  permission to spend money on a resumed goal. The manual explains why the latter can still require the user when a
  command would ordinarily run without asking.

- 2026-12-26 (R-ZZXEG): the maintainer chose to refuse a host incompatible with the templates' final destination in
  `host-option-silently-drops-template-sandbox.md`. Earlier instructions recommended a retry key and a host. Following
  them could start an ordinary session outside the requested sandbox or container.

- 2026-12-24 (R-ZZXEG): the maintainer approved one more refusal of something agents were taught: a template edit with
  `--resume-command` and no YOLO answer. Asked whether that may also refuse agents already running that learned the old
  form, the maintainer answered: "Yes, refuse it from them too". The refusal names the flags, so the agent can repeat
  the edit at once. Source: the triage outcome `template-resume-edit-keeps-yolo-answer.md` and the
  `approval-cards-tell-everything` plan.
- 2026-12-26 (R-ZZXEG, R-9FN1W, R-2C6C4): the maintainer approved the `template-validation-and-stacking` plan's
  exception for template writes that fail the save checks. An agent taught by an earlier release could give
  `--permissions` to a YOLO-only agent or pass `default` for a choice the agent type lacked. The refusal now gives the
  remedy for each field, including the four edit-only clear flags where applicable. An explicit clear lets the agent
  repair the template without guessing at the other fields.
- 2026-12-26 (R-ZZXEG): in the `template-validation-and-stacking` plan the maintainer approved two more exceptions for
  agents taught by earlier releases. Creating a template with a nonblank resume command now needs a YOLO answer too.
  Stacking can leave the launch unanswered or keep a YOLO warning where a template's "not YOLO" used to cover both
  commands. A refusal for a missing answer names both flags because either answers for the whole launch.

## Agent profiles

- undated (R-7XW7R, R-YD6ZS): before agent profiles were removed, `--agent` took a profile name; it is now the agent
  type flag; source: I0706.8.

## Listing JSON schema changelog

- undated (R-Q21HW, R-NW1CY): version 3 is the restart-only-resumes change: `restart_offer` lost `fresh_only` and
  `fallback_template`, while `resume` kept its spelling and meaning; source: I0707.9.
- undated (R-YD6ZS, R-YTD5P, R-7XYR0): version 4 is the profile removal: a session's `agent` became always its agent
  type's word or `custom`, and the profiles listing went; source: I0707.9.
- undated (R-97ZB5, R-NW1CY): version 5 is launch kinds: `restart_offer` gained `no_resume_command`, for a command
  launch with no resume command; source: I0707.9.
- undated (R-4WHFW, R-583WC): version 6 added the templates listing; source: I0707.9.
- undated (R-P932B): version 7 made session IDs and `caller.session_id` full entry-bound references, and host IDs and
  `caller_host_id` canonical entry UUIDs; source: I0707.9.
- undated (R-RMDS0, R-583WC): version 8 added the agents listing, and protocol 90 added its relay verb and reply tags;
  source: I0707.9.
- undated (R-59EY3): protocol 92 added the hosts' `tailscale` flag, additive under schema version 8; source: I0707.9.
- 2026-12-20 (R-43KJ4, R-ZZXEG, R-RMDS0): The maintainer approved changing the `farhelm agent hosts` state
  `tensorlake-changing` to `environment-changing` within schema 8. The phase moved to the environment contract. The
  agent instructions never named the old value.
- 2026-12-25 (R-RMDS0): the listings write the characters a table spells out as JSON escapes, still within schema
  version 8, because an escape changes no decoded value. The maintainer decided the fix on 2026-12-24 and approved the
  rule's wording on 2026-12-25; source: triage outcome `agent-json-listings-print-raw-hidden-characters.md` and the
  `agent-commands-answer-cleanly` plan.

- 2026-12-31 (R-7XYR0, R-RMDS0): In the planning answers for `agent-session-launch-settings`, the maintainer approved
  changing `custom` to `open_code`, `bash`, `zsh` and `cursor` for those launches within JSON schema version 8. The
  manual never taught agents to expect the old label for them. The same answers kept the optional `launch` object within
  version 8. Older builds can omit it even for a session with a recorded selection.

## Hyphen-leading values

- undated (R-T5BK9): before free-text values refused a separate hyphen-leading word, `host add dev --alias --tailscale`
  asked for a host aliased `--tailscale`, and `--effort --yolo` launched a custom agent with `--yolo` as its effort;
  source: I0711.12.

## Reserved agent words

- 2026-12-09 (R-RH61W, R-7K330): the detail's "a built-in name is never a custom agent ID" became "never becomes a new
  custom agent ID" when `antigravity-acp` turned into a built-in word, because a registration saved under that ID before
  keeps its sessions and templates while `--agent antigravity-acp` selects the built-in type; source: PR 2 of the
  `directly-integrated-harnesses-acp` plan, settled in its review.
- 2026-12-10 (R-ZZXEG, R-RH61W): R-ZZXEG's detail records the surfaced decision that an agent taught to pass a custom
  agent's ID to `--agent` reaches the built-in type once a later release makes that ID a built-in word, and R-RH61W
  cites R-8TTK1, which now states that exception; both summaries point to it; source: answered on the maintainer's
  behalf 2026-12-10 by the plans landing monitor, on a block of the `directly-integrated-harnesses-acp` plan.
