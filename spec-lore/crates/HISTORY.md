# History: crates

History behind the rules of the `crates/` module and the shared contracts under `crates/SHARED/`. Read before changing
or removing a cited rule; nothing here is a current rule.

## Agent credentials

- 2026-12-24 (R-EAJ19, R-5XH5Y): the maintainer decided that removing a credential also removes the staged copies an
  interrupted delivery left ("Clean up copies on removal"). Until then a removal unlinked only the file itself. Source:
  triage outcome `interrupted-delivery-leaves-token-copy.md`.

- 2026-12-19 (R-ZCNA5): the maintainer confirmed replacing the empty `ANTHROPIC_AUTH_TOKEN` with `farhelm-tokenless`
  when no token is selected for a Claude endpoint. The endpoint must ignore the resulting bearer header (R-K9KZ9).
  Source: planning of claude-tokenless-endpoint.

- 2026-12-19 (R-EWAC4): the maintainer confirmed that the OS error on a failed GitHub token read is useful and may be
  shown. Invalid bytes can be the token itself, so decoding failures still get fixed text.

- 2026-12-08 (R-ZCNA5): the agent-credentials file stopped carrying a Claude subscription login as
  `CLAUDE_CODE_OAUTH_TOKEN` when Farhelm removed subscription logins (R-RCF9H); the file format and the supervisor are
  unchanged, only the keys the helm writes narrowed; source: maintainer decision 2026-12-08, planning of
  remove-oauth-credential-shipping

## Agent relay

- 2026-12-24 (R-8K281, R-66SF7): the maintainer accepted that a link request whose answer is lost after the page opened
  still reads as never delivered, so a retry can open the page a second time. A page opened twice loses nothing. Source:
  triage outcome `open-url-lost-answer-says-retry-free.md`, plan `rules-terminal-and-agents`.
- 2026-12-24 (R-9972H): the maintainer decided that every untrue message gets the smallest correction that makes it
  true. A create whose answer was lost after it was sent therefore gets the host timeout's status on the REST surface,
  so that the launcher stops saying "Not launched." about it. Until then REST answered every lost answer alike, on the
  ground that no client had asked for a status of its own. Reusing the timeout's status, rather than adding a marker,
  was the plan's choice between the two the outcome allows. Source: triage outcome
  `launch-lost-host-answer-says-not-launched.md`, plan `launch-answers-tell-the-truth`.

- 2026-12-24 (R-5910C): a connection whose helm vanished counts as connected until the silence deadline ends it. The
  maintainer chose the deadline. Retiring older links when a new one is admitted was rejected, because a duplicate host
  entry's connection is admitted and dropped right after its hello, and would take the live connection with it. Source:
  the triage outcome of `agent-command-hangs-on-dead-link.md`, plan `hosts-reconnect-with-reasons`.
- undated (R-3Y589, R-5910C, R-96PYD, R-J8027, R-PKF9T): protocol 73 changed how the supervisor picks the helm
  connection for an agent request. Until then it picked the one holding a terminal attachment to the asking session,
  reasoning that this was the helm the user was looking at and would stay correct if several helms per supervisor were
  ever supported. Both halves were wrong: the UI attaches only the session on screen, so an agent in any other session
  was refused with "no helm is attached to this session" while its helm was connected; a monitor session that launches
  and deletes other sessions in the background could not use agent commands at all, and switching the UI away from a
  session broke its agent's commands within seconds; source: I0337.1
- undated (R-56C4C, R-87DJZ, R-8K281, R-JMKA8, R-PR9D0): an earlier rule that only the supervisor emits the Unavailable
  and Timeout kinds was too narrow and was replaced; source: I0340.5
- undated (R-9972H, R-HPPNW, R-MBTTZ, R-VS22Y, R-XKS48): bug: the full rendering of a legal near-frame-limit listing in
  a wrong-shape error pushed the agent's reply frame past the protocol limit, whereupon the size backstop replaced the
  whole outcome with a bare `Internal` and lost the mutation vocabulary; it also carried a session's raw invocation and
  cwd into an agent-facing error chain; source: I0342.6
- undated (R-76B1T, R-EQS6E): session-lifetime reservation of request keys reverses the July 2026 keep-forever decision,
  which protected against a retry racing Delete and re-creating the session. The maintainer chose session lifetime
  because a key that outlives its session protects nothing, losing a reply and then deleting and retrying is rare, and
  an agent's fresh request still needs the user's approval; source: I0355.1
- 2026-12-11 (R-N7W3Q): the summary and detail now say the helm recomputes an inherited launch's workspace-trust
  arguments for the destination and keeps the rest; both had said the helm launches the stored launch as is, leaving out
  the trust recompute R-89YGK already described. No behavior changed; source: plan `codex-guarded-review` and its
  landing spec review.
- 2026-12-24 (R-4TE2D, R-MZC01, R-XMMNT): the maintainer approved the wording under which a user's Delete or a Replace
  no longer waits out an environment launch that the asking agent started. Until then the Delete waited behind the
  agent's request for as long as the environment took to set up, up to thirty minutes. The planner did not choose to
  release the fence when the launch is handed to its own task, because an agent's Delete of the asking session, which
  R-3GFG3 refuses while the fence is held, would then go through during the launch; source: the maintainer's planning
  answers for the `deletes-finish-or-say-why` plan (triage outcome `delete-waits-for-agent-environment-launch`).

## Test support

- undated (R-20YJ5): plan-era statement: later milestones would extend the fake agent with fake on-disk records for
  status heuristics, conversation capture and resume. That was done; the fixture's record scripts (claude-record,
  codex-record and others) exist; source: I0809.3
- undated (R-1W173): an automated real-Claude leg of the spawn suite created a jj workspace and spawned into it, gated
  off in CI and enabled with FARHELM_REAL_AGENT=1. It was the Playwright e2e/tests/spawn.spec.ts, deleted with the
  browser interface (commit 6ef88c9a4); real-agent coverage is now the opt-in drift suite
  (`docs/harness-drift-tests.md`); source: I0809.6
- 2026-12-25 (R-1W173): the rule described relay tests driven by the fake agent's `agent-relay` script. The browser
  specs that ran the script went with the browser interface, and nothing has run it since. The script and the rule were
  removed. The alternative, one Rust end-to-end test that drives the script, was more work, and the separate steps have
  tests of their own. Source: triage outcome `agent-relay-fixture-unused.md`, under the maintainer's 2026-12-24 answer
  to correct every rule that is wrong.

retired: R-1W173

## Decisions

- 2026-12-08 (R-8F135): the maintainer decided that the rule that the helm and the supervisor meet only over the wire
  also forbids the build-time link, so the helm crate's dependency on the supervisor crate is debt, settling the open
  question between I0032.1 read as covering the build and the code's library dependency; no follow-up to move the shared
  code out exists yet; source: maintainer decision 2026-12-08
- 2026-12-08 (R-8F135): the maintainer decided that tests may keep a dev-dependency from the helm on the supervisor when
  they run the supervisor's own runtime in-process; only the non-test link is debt; source: maintainer decision
  2026-12-08
- 2026-12-08 (R-8F135): the test dev-dependency allowance was read to cover the helm unit test that pins the session
  markers the supervisor unit strips (`crates/farhelm-helm/src/units.rs`), which the planning survey for removing the
  non-test link listed under that decision, so the rule now names tests that pin names the supervisor owns; the
  maintainer has not confirmed that reading; source: D3 planning survey 2026-12-08
- 2026-12-08 (R-M6VSZ, R-B7SE2): the agent host was added beside the terminal host as a second crate that depends on no
  other workspace crate, with the layering check extended to both; its tests alone may depend on the terminal host, to
  compare the connection frames the two share. The test state sweep began ending agent hosts in `agents` directories;
  source: plan directly-integrated-harnesses-acp, PR 1.
- 2026-12-09 (R-B7SE2): the test state sweep's shutdown request became version 1's lifecycle frames as fixed bytes
  instead of the terminal host crate's codec, so no later protocol version can change what the sweep sends, and the
  terminal host crate became a test-only dependency of `farhelm-teststate`. The rule's title now names agent hosts
  beside terminal hosts, which it has covered since they were added; source: second review of PR 1 of plan
  directly-integrated-harnesses-acp.
- 2026-12-09 (R-B7SE2): the summary now says the sweep's request is version 1's lifecycle frames as fixed bytes, an
  obligation only the detail had stated, so a reader of the summary alone does not build the request from a host crate's
  codec; source: third review of PR 1 of plan directly-integrated-harnesses-acp.
