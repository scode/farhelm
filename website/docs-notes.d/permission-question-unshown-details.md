# A permission question doesn't show everything the agent sent

A directly integrated agent can put details of an action only in its private protocol fields. Farhelm doesn't show
those, and nothing on the permission bar says so. The maintainer accepted this (`CONTRACT/direct-agents.md`, R-N40W8;
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-2G0T3).

The same rules cover a second omission. If Farhelm never saw the action start, it ignores separate updates to the
action. Only the request's own details reach the bar. Check both limits when updating agent permissions.

Probably affected: "Work in a session", which says that the permission bar shows "the full command, path, or diff", and
the Antigravity page, which says the same.
