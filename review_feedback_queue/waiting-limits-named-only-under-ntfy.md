# The waiting sound and the Waiting filter do not say which agents they cannot cover

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm can see that Claude, Codex, Muse or Antigravity (Farhelm) is asking something. It cannot see it for Grok, OMP,
Goose, Pi or a custom agent. The Session waiting sound says that it plays "when a session starts waiting for your
answer", and the Waiting filter says "No waiting sessions", without that limit. A user of those agents counts on a bell
that cannot ring, while the agent stands at an approval prompt and reads Idle.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `other`. Only wording is missing, and the row's new-output mark still invites a look.

`AgentKind::waiting_alert_support` (`crates/farhelm-proto/src/lib.rs`, about 2153) answers `None` for Goose, Pi, OMP,
Grok, custom and unintegrated sessions, and only folder trust for Antigravity (TUI). The sound's text is in
`crates/gui/farhelm-gui/src/settings/choices.rs` (`Choice::SoundWaiting`, whose tooltip is also its help). The filter's
text is in `crates/gui/farhelm-gui/src/session_list/filters.rs:143`.

The sentence that is needed exists. `waiting_agents()` (`settings/ntfy.rs:322`) names the covered agents and adds
"Farhelm can't tell automatically when other agents are waiting", but it is shown only under the ntfy waiting switch
further down the same page.

Fix: put that text, or a short form of it, under Session waiting. For the list, add a line under an empty Waiting filter
when the view holds live sessions of agents Farhelm cannot read. Generate both from `waiting_alert_support`, so that
they stay true.

Confidence: confirmed from source. Possible cover: R-FN3KM, R-RW2D3, R-E7RV8 and R-5TEBF accept that these waits are not
detected. That part is settled and is not the complaint. R-GY219 requires the statement only for the ntfy switch.

The website's section on sounds does not mention the limit either, while its section on ntfy does. An agent that Farhelm
cannot read can still ring the bell by reporting itself blocked, which the text may say.
