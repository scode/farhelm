# Direct agent question forms

- The docs pages about Antigravity (Farhelm) and about when an agent shows as waiting name only permission requests. A
  form the agent asks the user to fill in now makes the session Waiting too.
- While a form waits, Enter doesn't send a draft and Ctrl+C doesn't stop the turn. Escape puts the form away first, then
  takes back waiting messages, then stops the turn. The Stop turn button stops it at once.
- Only an agent started after the update can send a form. One already running keeps asking in plain chat until it is
  restarted.
- Rules: R-YC4WY and R-ATSYP in `CONTRACT/direct-agents.md`, R-FW5K0 in
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`. Docs area: the Antigravity page and the agents overview.
