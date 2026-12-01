# History: crates/farhelm/src/agent

Read before changing or removing a cited rule; nothing here is a current rule.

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

## Hyphen-leading values

- undated (R-T5BK9): before free-text values refused a separate hyphen-leading word, `host add dev --alias --tailscale`
  asked for a host aliased `--tailscale`, and `--effort --yolo` launched a custom agent with `--yolo` as its effort;
  source: I0711.12.
