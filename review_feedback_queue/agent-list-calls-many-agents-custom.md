# Agents see OpenCode, Bash, Zsh and custom agents' sessions all as "custom"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has an OpenCode session and two Bash shells in one project and tells an agent to stop the OpenCode one. The app
names each by its agent. The list the agent reads calls all three "custom", the same word it uses for an unknown
command. The agent has to ask or guess from titles, although the manual tells it to use the agent to tell sessions
apart.

## Details

`agent_label` (`crates/farhelm-helm/src/agent_requests.rs:5295-5332`) uses the recorded agent kind and prints "custom"
for the generic kind. Cursor, OpenCode, Bash and Zsh map to that kind (`LaunchHarness::agent_kind`,
`crates/farhelm-proto/src/launch.rs:450-468`), and registered custom agents have a kind whose word is also "custom".

The recorded launch type (`info.launch.agent_type()`) is a closed set of words too, and the function already uses it for
Grok. Fix: use its word when there is one, and keep "custom" for undeclared commands. Showing a registered custom
agent's own ID needs a decision, since that is text the user typed.

Suggested bucket: `other`, because IDs, titles and folders still allow a right choice, and by default the user sees a
card.

Confidence: confirmed from source.

Possible cover: R-Y95TV (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`) and R-7XYR0
(`crates/farhelm/src/agent/CONTRACT.md`) specify the kind's word or "custom". The reason in R-Y95TV is that command
lines may hold credentials, which does not apply to the recorded launch type. Both rules would change.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
