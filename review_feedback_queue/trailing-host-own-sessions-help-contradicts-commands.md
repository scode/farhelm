# Host settings OwnSessions permission help contradicts active permissions when Commands permission is on

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

In Host settings → Permissions, the help text under "Manage sessions on this host without asking" unconditionally states
that other hosts and launch templates still need approval — and, when that switch is off, that agents must ask before
managing sessions on this host — even when "Run farhelm commands without asking" is turned on and already allows all of
those actions without asking.

## Details

Bucket: `high`. Elevated from reviewer's `other (borderline with high)` to `high` under the unattended higher-bucket
rule because this is directly contradictory copy inside a security permissions panel that tells users agents must ask
for same-host, other-host, and template actions while "Run farhelm commands without asking" is actively granting them.
Triage can move it to `other` if the adjacent switch and trailing parenthetical are considered sufficient mitigation.
From the trailing review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Host settings OwnSessions permission help falsely states agents must ask for same-host, other-host, and template actions even when Commands permission is on

Reviewer record `copy-hosts-approvals-and-goldens/f3` (finding, log line 11); location:
`crates/gui/farhelm-gui/src/hosts/settings.rs:567`.

- Reviewed commit: `9236782a9d43bff28bef935e336314d2cd6887aa`
- Suggested bucket: other (borderline with high: directly contradictory copy in a security permissions panel, though the
  immediately adjacent "Run farhelm commands without asking" switch accurately states the broader grant and the
  parenthetical flags the overlap, so a route to accidental security misconfiguration is mitigated rather than
  established as highest).
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

Introduced in `6add9ae0fa3031f713300ec3e064f2615a818e5d` and still present unchanged at
`9236782a9d43bff28bef935e336314d2cd6887aa` (after `#5692` / `#5705`) in
`crates/gui/farhelm-gui/src/hosts/settings.rs:567-581`, `Permission::OwnSessions` in `Permission::help()` was rewritten:

- Previously, when `OwnSessions` was off it scoped the claim to the switch itself ("This setting does not let
  agents..."), qualified the exclusions with "unless Run farhelm commands without asking covers them", and when
  `Commands` was on explicitly noted "this switch keeps its own saved value".
- After the rewrite:
  - With `OwnSessions` off and `Commands` on, the rendered help reads:
    `"Agents on this host must ask before managing sessions on this same host. Other hosts, launch templates, and host changes also need your approval. (Already covered because \"Run farhelm commands without asking\" is on.)"`
    — directly contradicting itself and contradicting the active effective permission (agents do NOT have to ask for
    same-host sessions, other-host sessions, or template edits/deletes).
  - With `OwnSessions` on and `Commands` on, it reads:
    `"Agents on this host can manage sessions on this same host without asking. Other hosts, launch templates, and host changes still need your approval. (Already covered because \"Run farhelm commands without asking\" is on.)"`
    — again falsely stating that other hosts and launch templates still need approval.
- This weakens `CONTRACT/agent-cli-approvals.md` R-4WE27 ("Its help explains the covered session actions, the requests
  that still ask, and that the fleet-wide permission already covers these actions") and R-532BN (explaining independent
  stored value when redundant), as `Permission::help`'s own doc comment notes it should explain "the behavior the shown
  values give".

How to verify: Inspect `crates/gui/farhelm-gui/src/hosts/settings.rs:567-581` and
`crates/gui/farhelm-gui/src/hosts/settings/tests.rs:1452-1488` (`each_permissions_help_follows_its_switch`) at
`9236782a9d43bff28bef935e336314d2cd6887aa`. Conclusion is supported directly by source and contract analysis.

Fix: Scope the `OwnSessions` help text to what _this switch_ grants (e.g., "This setting lets/doesn't let..."), qualify
other hosts and launch templates with "unless \"Run farhelm commands without asking\" is on" (or tailor the wording when
`shown(Permission::Commands)` is true, as `Permission::Commands` already does for `shown(Permission::OwnSessions)`), and
note that the switch keeps its own saved value when `Commands` is on.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-hosts-approvals-and-goldens/f3` (finding), group `copy-hosts-approvals-and-goldens`, findings log line 11
