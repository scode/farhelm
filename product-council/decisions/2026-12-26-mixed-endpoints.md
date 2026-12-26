# What if host startup settings conflict with Farhelm’s endpoint?

- Outcome: tentative
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `agent-endpoint-loses-to-host-settings.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-26

## The question

What if host startup settings conflict with Farhelm’s endpoint? The rules leave mixed settings undefined. A real
outbound request was not observed. On Nov 9 you accepted undefined mixed credentials with bounded best-effort
improvements for custom images.

## As the user

A shell startup file can change the address Farhelm chose for an agent, so the configured address and the actual
destination can differ.

## Decision

Reapply the selected address and token together after shell startup on managed Claude Code launches and restarts,
without refusing launches. Keep the change bounded and warn that delivery does not verify actual use.

## Why

This covers the established shell override. Agent settings and ordinary interactive terminals can still interfere, and
the agent’s own precedence remains unverified.

## Where the members differed

Two initially proposed this alternative. The third moved from advice alone after checking the earlier exception for
managed credentials. They agreed on best effort and still saw a meaningful gap. The maintainer's options were expanded
after debate to include Reapply and explain.

## Members' answers

### A, first answer

#### As the user

Months ago I put a gateway address for Claude in my server's startup file. Now I choose a new endpoint and token in
Farhelm, which says they were saved and sent. Claude keeps using the old gateway, and I blame the new one. Worse, my new
token may be going to the old gateway. I'd expect the choice I just made to win, or to be told why it can't.

#### Decision

In Claude sessions Farhelm starts, the chosen address and token win together over the host's startup files. Host
settings also says what can still override them: Claude's own settings file, and startup files in terminal tabs. "Saved
and sent" shouldn't suggest that the endpoint is in effect. Farhelm doesn't refuse launches.

#### Why

A warning alone leaves the user to fix something Farhelm can fix, and a token could still reach the wrong server.

The fix is smaller than option B suggests. Farhelm's own launch helper already runs after the startup files and sets
other variables there. It can apply this pair again from the private file on the host, without storing the token
anywhere new. The rules already list credentials chosen in Farhelm as an exception to "behave like the user's own shell"
(R-06JRG).

Refusing every unresolved conflict would mean interpreting all of Claude's configuration sources, and could break
working setups.

#### What the user would still run into

- **Claude's own settings file may still win:** a typical gateway user could have one. Farhelm could look for the
  conflicting names there and warn about that host, without reading the values. I'd do that next if the conflict is
  confirmed.
- **Typing `claude` in a terminal tab still follows the startup files:** this is not strictly necessary, but it matches
  an ordinary terminal, and the help would say so.
- **Another Claude login method on the host, such as an API key, can still interfere:** the help should mention it.

#### Doubts

I couldn't confirm that Claude's settings file beats what Farhelm supplies. If it does, the first limit matters more,
and the check belongs in this fix. Someone may also override the address in a startup file on purpose. Choosing None in
Farhelm keeps that working.

Option: other Confidence: unsure Limits: avoidable

### A, final answer

#### As the user

Months ago I put a gateway address for Claude in my server's startup file. Now I choose a new endpoint and token in
Farhelm. Claude keeps using the old gateway, and my new token may be going there. I'd expect the choice I just made to
win.

#### Decision

In Claude sessions Farhelm starts or restarts, the chosen address and token are applied together after the startup
files, so they win over them. No launch is refused. A note beside the choice says that Claude's own settings on the
host, and startup files in terminal tabs, can still override it, and to clear those first. "Saved and sent" must not
suggest that the endpoint is in effect.

#### Why

The November ruling was about custom images, but its written rule already covers hosts too. It has two halves, and both
fit here:

- **The promise stays modest.** Mixed credentials remain "undefined", so Farhelm needn't promise to beat every other
  source.
- **Do better where it's cheap.** The startup-file conflict is confirmed in the code, and one existing step after the
  startup files can fix it.

Claude's own precedence is unknown, so handling it falls outside the gate for now. The note covers it. I'd set a limit
like November's, about 100 lines, and bring it back if it grows past that.

#### What the user would still run into

- **Claude's own settings file may still win:** a previous gateway user could have this. Checking it for conflicting
  names would allow a warning on that host, but Farhelm promises not to read credentials from agents' settings, so that
  needs your decision.
- **Typing `claude` in a terminal tab follows the startup files:** this matches an ordinary terminal, and the note says
  so.
- **Hosts need an Update first:** necessary.

#### Doubts

Which source Claude prefers should be checked before the note is worded. The answer wouldn't change this decision, only
whether the settings-file check is worth proposing.

#### What changed

The decision holds. The chair's question made me separate the promise from the improvement and add a size limit. B
worries about credentials changing during startup. The file is replaced as a whole, so reading Claude's address and
token from it together always gives a matching pair, at worst a newer one. C is unsure because of Claude's precedence,
but reapplying the pair is right either way.

Option: other Confidence: confident Limits: avoidable

### B, first answer

#### As the user

I’ve switched Claude Code to my company’s new gateway. Farhelm says it sent the credentials, but restarting Claude still
gets me an error from the old gateway. I’d want to know immediately that my server’s login settings could override the
address, especially if the new token could go there too.

#### Decision

Warn beside the endpoint choice that existing startup or agent settings can override it and potentially send the token
elsewhere. Tell me to remove conflicting settings or choose None and configure everything on the host, and distinguish
successful delivery from verified use.

#### Why

The login shell runs after Farhelm supplies the address and token. It can replace one independently of the other. The
source establishes that possibility, but nobody observed a request or established which settings Claude itself would
prefer.

The maintainer previously chose one source of credentials per agent and explicitly limited the complexity of reconciling
mixed configurations. That still makes sense. Farhelm deliberately loads the user’s ordinary shell environment, and
enforcing a pair at one launch point wouldn’t settle what an agent subsequently reads or what happens in an interactive
terminal.

#### What the user would still run into

Someone who misses the warning, imports settings or later changes their login files could still use an unintended
endpoint. That matters. Checking the pair after shell startup and refusing conflicting managed launches could prevent
some cases, at the cost of changing existing setups. It wouldn’t establish the final destination in every case.

#### Doubts

The potential consequence of sending a token elsewhere makes a narrowly scoped launch check attractive. I’m unsure how
cheaply it could cover the relevant launches without giving false reassurance.

Option: A Confidence: unsure Limits: avoidable

### B, final answer

#### As the user

I switch Claude Code to a new gateway in Farhelm. I expect its address and token to travel together, even if I’ve
forgotten an old setting on the server. I’d also want to know whether Farhelm actually verified which gateway Claude
uses.

#### Decision

Apply the selected address and token together after shell startup for Farhelm-launched Claude sessions and restarts.
Warn about conflicting host and agent settings, distinguish delivery from effective use, and leave launches available.

#### Why

The November ruling establishes one owner for an agent’s credentials and calls for bounded, best-effort improvements
when configurations overlap. That reasoning applies equally to SSH hosts. A forgotten startup setting is plausible, and
Farhelm already makes selected credentials an explicit exception to ordinary shell behavior.

The existing launch helper provides an opportunity to address the confirmed override. Keep the improvement narrow,
preserve one consistent credential snapshot per launch, and avoid interpreting arbitrary agent configuration. If
accomplishing that requires substantial new machinery, return the complexity decision to the maintainer.

Unknown Claude settings precedence gives insufficient grounds to refuse launches or rewrite user settings.

#### What the user would still run into

Claude’s own settings or other authentication choices may interfere. If precedence is established, a targeted conflict
warning could help. Interactive terminal tabs still follow shell startup, so manually launching Claude there can behave
differently. Changing that would require intervening in interactive shell initialization. Users managing credentials
entirely on the host should choose None.

#### Doubts

The effective destination remains unverified. That matters to the warning and any further enforcement, but the confirmed
startup override independently warrants addressing.

#### What changed

I retain the decision. A and C make a persuasive case for the existing launch helper, although rereading a credential
file independently could violate the single-snapshot rule. The November complexity limit should govern that tradeoff
too.

Option: other Confidence: confident Limits: avoidable

### C, first answer

#### As the user

Months ago I put an old proxy address for Claude Code in my server's shell startup file. Today I set a new Claude Code
endpoint and token in Farhelm's Host settings and see that credentials were saved and sent. When I launch Claude Code,
my startup file silently overwrites the address. At best, Farhelm's setting quietly fails while Codex right beside it
works; at worst, if the startup file sets only the address, Claude sends my new token to the old proxy.

#### Decision

Re-apply Farhelm's chosen Claude Code endpoint address and token together after shell startup when launching sessions,
so startup files cannot override the endpoint or split the token onto another address. Combine this with Option A's
warning when selecting an endpoint: tell users to remove conflicting host or agent settings and clarify that terminal
tabs still follow shell startup files.

#### Why

A warning alone (Option A) still lets a forgotten `export ANTHROPIC_BASE_URL` leak a new token to an old proxy and
leaves Claude inconsistent with Codex, whose endpoint already wins via its post-shell profile. Fixing the cause is
small: both terminal-hosted and direct launches already run `farhelm internal launch` after the login shell (`-l -i`)
finishes and before `exec`, specifically to enforce launch guarantees like working directory and `PATH`. Having that
shim read the atomic `agent-credentials` file (via a non-secret path in `LaunchSpec`) and re-apply Claude's paired
`ANTHROPIC_BASE_URL` and `ANTHROPIC_AUTH_TOKEN` closes the split-token hazard cleanly with no secrets in specs or argv.
Unlike Option B, this avoids parsing Claude's private config files or refusing launches on unverified precedence rules
that could break custom setups.

#### What the user would still run into

- Interactive terminal tabs run the user's shell directly, so startup files still win there; hooking shell startup would
  avoid this at high fragility, and the warning advises clearing old exports (small).
- Conflicting entries in Claude's own settings file or an ambient `ANTHROPIC_API_KEY` can still interfere; parsing and
  refusing on them (Option B) is brittle, and the warning advises clearing them (small).
- Hosts running an older supervisor need an Update first (necessary).

#### Doubts

Claude Code's `settings.json` precedence over environment variables was not verified live. If keeping supervisor launch
behavior unchanged is strongly preferred, Option A is simpler.

Option: other Confidence: confident Limits: small

### C, final answer

#### As the user

Months ago I put an old proxy address for Claude Code in my server's shell startup file. Today I pick a new Claude Code
endpoint and token in Farhelm's Host settings and see that credentials were saved and sent. When I launch Claude Code,
my startup file silently overwrites the address. At best, Farhelm's choice quietly fails while Codex right beside it
works; at worst, if the startup file sets only the address, Claude sends my new token to the old proxy.

#### Decision

Re-apply Farhelm's chosen Claude Code endpoint address and token together after shell startup on new and restarted
sessions, without refusing launches, as a bounded best-effort improvement. Keep the rule that mixed host credentials are
undefined: warn beside the endpoint picker to remove conflicting startup or agent settings (or choose None), distinguish
delivery from verified use, and note that interactive terminal tabs still follow shell startup files.

#### Why

This applies the Nov 9 ruling (`TRIAGE_OUTCOMES_ARCHIVE.md:20050`) directly to SSH hosts: keep the either/or product
contract (`R-8SJ0X`), and make behavior better where a simple fix stays under a hard complexity gate (~100 lines, no new
settings, documented as best-effort in `INTERNALS`).

Both terminal-hosted and direct launches already run `farhelm internal launch` after `-l -i` finishes and before `exec`,
and `R-06JRG` already exempts Farhelm-chosen credentials from ordinary shell behavior. Reading
`<state_dir>/agent-credentials` (via a non-secret path in `LaunchSpec`) right before `exec` and re-applying Claude's
`ANTHROPIC_BASE_URL` and `ANTHROPIC_AUTH_TOKEN` closes the confirmed split-token hazard cheaply with no secrets in specs
or argv. Contrary to Member B's snapshot concern, Claude does not bake its URL into `LaunchSpec` before shell startup:
both Claude keys live together in the single atomic `agent-credentials` file, so reading it once in the shim always
yields one matched pair (Codex's profile URL is already post-shell and shouldn't be mixed with a re-read token). Because
Claude's own settings precedence is unverified and parsing its config files risks exceeding the complexity gate and
breaking custom setups, we stop at warnings there.

#### What the user would still run into

- **Claude's own settings file (`~/.claude/settings.json`):** if it beats process environment variables, a typical
  gateway user could still hit a silent override or split token. Checking for conflicting key names without reading
  values and warning on that host would avoid silent failure if that precedence is confirmed (avoidable).
- **Interactive terminal tabs and other host auth vars (`ANTHROPIC_API_KEY`):** typing `claude` in a tab still follows
  shell startup files; intervening in interactive shell startup is fragile, and the warning advises clearing old
  settings (small).
- **Older supervisors:** need an Update before post-shell re-application takes effect (necessary).

#### Doubts

Claude Code's `settings.json` precedence remains unverified; if confirmed to beat process env vars, a small key-name
conflict warning on that host is the natural next step within the same complexity gate.

#### What changed

Changed `Confidence` from `unsure` to `confident` while keeping `other` and `Limits: avoidable`. The Nov 9 ruling
settles how to handle unverified agent-config precedence: preserve the either/or contract with a clear warning, apply
the cheap post-shell Claude pair fix under a hard complexity gate as best-effort, and skip brittle config parsing or
launch refusals. Also addressed Member B's snapshot concern by noting that Claude's URL and token come together from one
atomic read in the shim.

Option: other Confidence: confident Limits: avoidable

## Maintainer review

The maintainer agreed and gave no reason.

The maintainer chose to reapply both the address and token after shell startup for Claude Code launches and restarts.
Keep launching and explain remaining conflicts.
