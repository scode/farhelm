# History: crates/farhelm-supervisor/src/hosts

Read before changing or removing a cited rule; nothing here is a current rule.

## Agent hosts

- 2026-12-08 (R-9Q4QD, R-YQ6Q2, R-M3TA9, R-ZRHFN, R-R8SFF, R-R41GB): agent hosts got their own socket directory,
  `<state dir>/agents`, held to the rules of `hosts`, and `stop-terminal-hosts` kept its name and command line while it
  began stopping the hosts in both directories, which made exit 0 stronger as R-Y439T allows. Callers now run it when
  either directory exists, so a state directory with agent hosts and no `hosts` no longer skips the stop. `agents/` plus
  an 8-character name is exactly as long as `supervisor.sock`, so the socket-length bound for agent hosts is "never
  longer" where the terminal hosts' is "shorter"; source: plan directly-integrated-harnesses-acp, PR 1.
- 2026-12-09 (R-B2T5W): the stop path, `end_host_at` and the verified signal's re-check of a socket now offer protocol
  version 1 in `Hello` and accept only `Welcome` for it, rather than the terminal client's own version. Both were 1
  already; the change is that the stop path no longer follows the terminal client when its version moves, because the
  agent host's contract pins `Hello` offering 1 then `Shutdown` as the exchange every version of either host answers
  alike (`crates/agent-host/CONTRACT.md`, R-6Z86Z); source: review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-B2T5W): the stop path's lifecycle connection wrapped the terminal client's connection, so it decoded the
  host's answers with the terminal host's data codec of this build's protocol version. It is now a client of its own
  (`hosts::lifecycle`) with a fixed version-1 codec for `Hello`, `Welcome`, `Shutdown` and `Goodbye`, sharing only the
  connect rules and outcome classes, so a later protocol version cannot change what the stop path sends or how it reads
  the answer. The rule now cites the terminal host's half of the guarantee too (`crates/terminal-host/SPEC.md`,
  "Connections and version negotiation", "Change policy"), beside the agent host's; source: second review of PR 1 of
  plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-9Q4QD): the rule's title became "The private socket directories", since it has covered `agents` beside
  `hosts` since agent hosts were added; source: second review of PR 1 of plan directly-integrated-harnesses-acp.
