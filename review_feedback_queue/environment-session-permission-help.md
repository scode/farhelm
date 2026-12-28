# Session-owned sandbox and container help incorrectly says agents can manage sessions on any host

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Turning on Run farhelm commands in a session-owned environment shows a misleading description of which sessions its
agents can manage.

## Details

### Source from `hosts/l1`

Change under review: 8eaae5ba571ea4fc694a58081719ed4650a2bfed

Location: `crates/gui/farhelm-gui/src/hosts/settings.rs:673-676`

Host settings are offered when idle (crates/gui/farhelm-gui/src/hosts/offers.rs:620, menu.rs:530-546).
settings.rs:2292-2325,2340-2376 always render both switches. The new OwnSessions help repeats the unconditional Commands
claim at 689-692. Compare crates/farhelm-helm/src/agent_requests.rs:397-426,517-523,2159 and
CONTRACT/agent-cli-environments.md:103-111,143-147. The permission applies inside the environment only. Pass
is_session_owned into both help branches and cover an environment with the switch on alongside the ordinary SSH fixture
in each_permissions_help_follows_its_switch.

Suggested bucket: other, incorrect explanation only, no change in effective permissions

Confidence: confirmed (source only)

Possible cover: none

Proposed drop: none
