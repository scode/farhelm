# Can naming a host silently override a sandbox template?

- Outcome: confident
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `host-option-silently-drops-template-sandbox.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-26

## The question

Can naming a host silently override a sandbox template? The existing launch contract permits an explicit host to replace
the template destination. Refusing it changes compatibility.

## As the user

An agent following the retry instructions can accidentally start directly on the host instead of inside the template’s
sandbox.

## Decision

Reject a host argument that would remove sandbox or container isolation. Tell the agent to leave out both the host
argument and the retry key. When combining templates, a later template that specifies a host may still deliberately
replace the earlier destination. Automation using the rejected combination must change.

## Why

A successful launch on the wrong machine is worse than a refusal. A separate template allows an intentional direct
launch. After a timeout the caller still needs to check for an existing session.

## Where the members differed

All three agreed from the start. An explicit override could save work for a minority of callers.

## Members' answers

### A, first answer

#### As the user

I made a template that starts work in a sandbox because I don't want that work touching my machine. I tell an agent to
use it. The agent adds a host name because its instructions recommend a retry key, and a key needs a host. The session
then runs directly on that machine. The card shows an ordinary launch and never mentions the sandbox. I'd be angry,
because the sandbox was the reason for the template.

#### Decision

Refuse a request that names a host when the chosen templates end in a sandbox or container. The refusal says nothing was
started and tells the agent to leave out the host and retry key. Applying a later template that names a host still
works.

#### Why

A named host may replace a template's ordinary host, since that only changes the machine. Dropping a sandbox changes how
protected I am, so it shouldn't be a side effect.

Explaining it on the card (B) fails where it matters most: a host that lets agents act without asking shows no card. The
agent also can't see the problem coming, because sandbox templates are left out of its template list.

Farhelm already refuses a retry key without a host for these templates, and refuses a host when copying a sandbox
session. This closes the one combination that passes silently. The manual should state the exception beside its
retry-key advice.

#### What the user would still run into

- If I do want that template's settings directly on a machine, the agent can't do it in one step. This is avoidable with
  an explicit "no sandbox" option. It's small, because I can use New or save a second template.
- Sandbox launches still have no retry key, so after a timeout the agent must check the session list. This is avoidable
  by supporting keys there. It's small, because every such launch shows me a card, so a duplicate needs my approval.

#### Doubts

Someone may rely on the override today. They would get a clear refusal, not a wrong launch.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I have a template for trying unfamiliar repositories in a container. I ask my agent to use it on my build machine. I'd
understand that as choosing where the container runs. Finding the repository running directly on the machine would be
alarming, even if I'd approved a card naming that machine.

I'd much rather get a refusal that explains which request will keep the container.

#### Decision

Refuse a host argument that would replace a template's sandbox or container. Explain how to launch the template without
a host or retry key, and preserve deliberate destination changes through stacked templates.

#### Why

Naming a machine doesn't establish an intention to remove isolation. Farhelm's own retry advice encourages naming one,
and agents cannot even list recipe templates to discover the exception.

A clearer approval card would help only when a card appears. A reply after launch comes too late. Refusing the
combination also avoids having to communicate a discarded destination through every approval and reply.

Check the destination the templates collectively select. An earlier sandbox template followed by an explicit
ordinary-host template already expresses a different choice. Keep ordinary host overrides working too.

#### What the user would still run into

Existing automation deliberately using a sandbox template for its other settings while overriding its destination will
stop working. It can use a separate ordinary-host template. A dedicated explicit override could avoid that migration,
but this use requires intentionally discarding a destination the automation could specify separately.

A sandbox launch still lacks reliable keyed retries. After an uncertain result, check sessions before retrying. Removing
that limitation would require keeping retry records outside the newly created environment.

#### Doubts

I don't know how many existing scripts rely on the override. The consequence of guessing wrong outweighs that
compatibility cost.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

I make a sandbox template so risky agent work stays off my machine, then ask an agent to start a session from it.
Following Farhelm's manual, the agent includes a retry key and a host name. Farhelm silently drops the sandbox and runs
the session directly on my machine—with no approval card at all if that host allows agents to act without asking. Even
when a card appears, nothing says a sandbox was requested and replaced.

#### Decision

Refuse combining a host name with a sandbox or container template, and explain how to launch the template without a host
or retry key. Keep explicit template-to-template overrides where a later host template replaces an earlier sandbox
template, and note the exception beside the retry-key advice in the manual.

#### Why

Silently stripping isolation breaks a security boundary. Worse, sandbox launches always require an approval card,
whereas dropping the sandbox via a host name turns the request into an ordinary create that standing host permissions
can auto-approve unattended—which Option B cannot prevent. Agents hit this naturally because `template_listing` omits
recipe templates while `agent_instructions.rs` recommends `--idempotency-key` with `--host` well before the exception.
Existing host-override tests exist for ordinary templates pinned to stale hosts, not for bypassing sandboxes.

#### What the user would still run into

- Because recipe templates are omitted from the agent template list, an agent may hit one refusal before retrying
  without a host or retry key. Listing them as read-only sandbox entries would avoid that extra round-trip; one clear
  refusal is minor (`small`).
- Deliberately overriding one sandbox template onto a host with a host flag no longer works without passing launch flags
  directly or stacking a host template (`small`).
- Stacking a later host template over a sandbox template still replaces the sandbox without noting it on the approval
  card; adding override details to cards would avoid this, and the stacked case is rare and deliberate (`small`).

#### Doubts

None.

Option: A Confidence: confident Limits: small

## Maintainer review

> I agree because launching this way would violate what you're actually asking for. If you're composing multiple
> templates on top of each other, like the Emacs keyboard-style launching mechanism, that's okay because that's what the
> defined behavior is. Every template you tag on overrides whatever you already gave, but in this case, you're saying,
> "launch with this template," and then there's some hostname being passed. This is just fundamentally incompatible, and
> it is conflicting in nature, and therefore should be refused.

The maintainer chose “Refuse and explain”. They kept ordered template overrides and did not request a new way to
override the destination.
