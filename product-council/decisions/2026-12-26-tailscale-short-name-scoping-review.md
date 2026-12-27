# Follow-ups after restricting short Tailscale host names to your own tailnet

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of tailscale-short-name-scoping
- Commit: 398e2d8fad79cf03cc71de12d9cae3a0c767234f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes made short Tailscale host names (like `dev` instead of a full Tailscale address) match only Tailscale's
own assigned names for machines in your own tailnet — never a machine's self-reported hostname when Tailscale lists it
under a different name, and never a machine shared from someone else's tailnet. That matching rule controls whose SSH
host key Farhelm trusts and which machine receives your SSH login answers. Shared machines now require their full
Tailscale name or Tailscale IP, short names are refused when Farhelm cannot tell which tailnet is yours, and when a
Tailscale name matches nothing, Farhelm explains where to look in Tailscale and shows a limited list of unverified
suggestions from your own tailnet (plus a separate "Outside your tailnet" section when a matching machine belongs to
another tailnet) without connecting automatically. Three follow-up questions came out of reviewing these changes:

1. **Address-change refusal for unrecorded container hosts promising that renaming in Tailscale restores access:** When
   a container host holds containers or recipe images and Farhelm has never recorded which machine and account it uses
   (for example, an older host from before Farhelm began recording that identity), Farhelm refuses to let you edit that
   host's saved address in Host settings because it cannot verify that a new address reaches the same machine. Today
   that refusal tells you that renaming the machine back to the saved name in Tailscale "makes it reachable again, as
   long as no other machine uses that name." Under the new rule, that promise is no longer true when the saved address
   is a short name for a machine shared from another tailnet or while Farhelm cannot tell which tailnet is yours — in
   those cases, renaming cannot restore access, leaving **Forget this host** (reached through Remove, which drops
   Farhelm's records of the host, its containers, and its recipe images while leaving the machine alone) as the only way
   out unless Farhelm's inability to identify your tailnet is temporary. Should Farhelm leave the refusal wording as it
   is for good, update the refusal wording so it tells the truth about when renaming can help and otherwise directs you
   to **Forget this host**, or query Tailscale live when refusing the edit to give tailored advice?
2. **Self-hosted Tailscale control servers that embed usernames in machine DNS names:** To confirm that a short
   Tailscale name belongs to your own tailnet, Farhelm checks that everything after the first dot in the machine's
   assigned Tailscale DNS name matches your tailnet's domain suffix exactly. Some older self-hosted Tailscale control
   servers (such as older Headscale setups) embedded a username between the machine name and the network domain (such as
   `dev.alice.example.net` instead of `dev.example.net`). If a server did that, Farhelm would refuse short names whose
   extra label did not match your tailnet domain and tell you to enter the full Tailscale name instead, failing safely
   without trusting the wrong machine. Should Farhelm leave exact tailnet-domain matching as it is for good, pause to
   verify what current self-hosted control servers report before deciding, or investigate and widen short-name matching
   to support embedded-username names (which touches the SSH host-key trust boundary)?
3. **Anything else needed after these changes:** Beyond those two questions, does anything else in these changes need a
   fix, follow-up, or decision?

## As the user

1. I have an older container host saved in Farhelm under a short Tailscale name like `dev` for a machine a colleague
   shared from another tailnet, and Farhelm never recorded which machine and account it uses. After updating Farhelm,
   the host stops connecting, and the Hosts screen tells me to enter its full Tailscale name. I open Host settings to
   change the address, and Farhelm refuses, telling me that renaming the machine to `dev` in Tailscale "makes it
   reachable again." I ask my colleague to rename the machine, and nothing changes, because a short name can no longer
   reach a machine from another tailnet. I want the refusal to tell me honestly when renaming can work and when my only
   way out is **Forget this host**.
2. I run my own self-hosted Tailscale-compatible server (such as Headscale) and enter a short name like `dev` for one of
   my machines. On a current Headscale server, it connects normally. On a nearly two-year-old server that still embeds
   usernames in machine names (or another service with the same habit), Farhelm refuses the short name and shows the
   full Tailscale name to enter instead. Typing that full name once is a minor annoyance, and much better than risking
   signing in to the wrong machine.
3. I previously saved one of my own machines in Farhelm as `dev` because that is what the machine calls itself, while
   Tailscale lists it as `dev-1` because `dev` was already taken. It has worked for weeks, and after I update Farhelm it
   stops connecting because short names now match only Tailscale-assigned names. The app helps me find the replacement
   name once it breaks, but I read release notes before updating specifically to learn when an update will stop a
   working host from connecting and what address change will restore access.

## Decision

1. **Address-change refusal for unrecorded container hosts — confident:** Update the address-change refusal message for
   hosts saved under a short Tailscale name so it explains that renaming the machine in Tailscale can only make the host
   reachable again when the machine is in your own tailnet and Farhelm can tell which tailnet that is (while keeping the
   existing rename advice for hosts saved under a full Tailscale name). Otherwise, direct the user to **Forget this
   host** (reached through Remove) and explain that forgetting drops Farhelm's records of the host, its containers, and
   its recipe images while leaving the machine itself alone; if Farhelm temporarily cannot identify your tailnet,
   retrying once Tailscale reports it can still restore access without forgetting. Leaving the untrue promise alone was
   turned down because it sends users (and sometimes teammates) on a futile rename. Querying Tailscale live inside the
   address-edit refusal to tell which case applies was turned down because it adds wait time and new failure modes when
   the connection error in the Hosts screen already explains why Tailscale rejected the name.
   - _Limits:_ Without a previously recorded machine and account, Farhelm still cannot verify a new address for that
     container host, so an unrecorded container host saved under a shared machine's short name still requires **Forget
     this host** and loses Farhelm's records while leaving the remote machine untouched (necessary, because Farhelm has
     no recorded identity to verify the new address against). Because the refusal states the condition generally rather
     than querying Tailscale live, the user has to match it against the connection error already shown in the Hosts
     screen (avoidable by adding a live Tailscale lookup; small, because Hosts already gives Tailscale's exact refusal
     reason).
2. **Self-hosted Tailscale control servers with embedded usernames — confident:** Leave exact tailnet-domain matching as
   it is for good, with no further investigation scheduled unless someone reports a current self-hosted control server
   that embeds usernames in machine names. Short Tailscale names continue to match only machines whose assigned
   Tailscale domain matches your own tailnet exactly, and entering the full Tailscale name always works. Scheduling an
   investigation was turned down because Headscale (the server that prompted the question) stopped embedding usernames
   in machine names by default in 0.23.0 and removed the option altogether in 0.24.0. Widening suffix matching was
   turned down because matching a broader parent domain cannot prove two machines belong to the same tailnet and would
   weaken which machine's SSH host key Farhelm trusts.
   - _Limits:_ On an older Headscale server (before 0.24.0 with username labels enabled) or another self-hosted control
     server that embeds an extra label in machine names, short names are refused and the user must enter the full
     Tailscale name that Farhelm displays (avoidable by widening suffix matching with a reliable way to prove
     same-network membership; small, because current Headscale no longer uses that format, Farhelm fails safely, and
     entering the shown full name once works immediately).
3. **Anything else needed after these changes — confident:** Alongside the wording fix in question 1, put back an
   explicit upgrade warning and address-change instruction in the upcoming release notes for hosts previously saved
   under a machine's own hostname that Tailscale does not list for it (such as a machine calling itself `dev` that
   Tailscale lists as `dev-1`), matching the warning already in the upcoming release notes for shared machines — that
   warning had been accidentally dropped when the notes were updated for the own-tailnet change. Leave everything else
   in these changes as it is, including keeping the "Outside your tailnet" heading for matching machines from another
   tailnet. Leaving the warning out was turned down because the final release notes are edited from those upcoming
   notes, so a missing upgrade warning can easily go unpublished when the release ships. Changing "Outside your tailnet"
   to a broader heading was turned down because it could mislabel a machine only if a Tailscale server mixed full domain
   names and bare single-label names in the same network (which no known server does), and softening the heading would
   make real shared-machine refusals less clear.
   - _Limits:_ Hosts previously saved under a machine's self-reported hostname or a shared machine's short name still
     need a one-time address edit after updating (necessary, because Farhelm cannot safely guess which machine to
     trust). The website's host-management help pages omit the own-tailnet short-name limit until those help pages are
     next updated (avoidable by updating the website immediately; small, because the refusal message in the app already
     states the rule and shows what to enter). If a control server ever returned a mix of full domain names and a bare
     single-label machine name, Farhelm would list that bare machine under "Outside your tailnet" because it lacks your
     tailnet's domain suffix (avoidable by changing or splitting the heading; small, because no known control server
     returns names in that format and the machine's displayed Tailscale IP still works).

## Why

1. Telling a user that renaming a machine "makes it reachable again" when renaming cannot work violates the 2026-12-24
   truthful-messages ruling (`product-council/decisions/2026-12-24-messages-tell-the-truth.md`). The maintainer accepted
   the underlying recovery gap in `R-S6JK2` (`CONTRACT/environments-containers.md`) separately from the planner's note
   keeping `unrecorded_machine_message` (`crates/farhelm-helm/src/hosts.rs`) unchanged, and the draft release note
   already mentions the exception. Qualifying the refusal wording in `unrecorded_machine_message` for short names (while
   keeping full-name rename advice intact) takes a few lines and a test update, whereas Option C's live Tailscale lookup
   inside `confirm_new_address` would add subprocess latency, timeout handling, and new failure paths to an instant
   refusal when Hosts already explains why Tailscale rejected the name.
2. Members A and B verified from Headscale's release history and current code (`hscontrol/types/node.go`) that Headscale
   stopped embedding usernames in MagicDNS names by default in 0.23.0 (September 2024), removed the option in 0.24.0
   (January 2025), and now builds `<node>.<base_domain>` directly. That answers the factual uncertainty that prompted
   Option B. Exact suffix matching in `Status::local_suffix` and `Peer::is_local`
   (`crates/farhelm-helm/src/ssh/tailscale.rs`) therefore works with current Headscale as written, fails closed on
   `R-8NGCK` without weakening SSH host-key trust, and avoids spending effort investigating a retired format unless a
   current server is reported.
3. Comparing `releasing/changelog.d/tailscale-assigned-names.md` across the two unreleased PRs showed that the second PR
   accidentally dropped the first PR's explicit upgrade warning and `-1` example for hosts previously saved under
   self-reported hostnames. Because release-time curation rewrites from the draft fragment rather than git history, a
   dropped caveat can easily stay missing; because Q1 amends unreleased work, editing that same fragment alongside Q1
   costs a sentence or two with no separate PR. Meanwhile, the bare-`dns_name` edge case in `Status::resolve_short`
   (`crates/farhelm-helm/src/ssh/tailscale.rs`) requires a single status response mixing qualified DNS names with a bare
   single-label `dns_name` (which neither Tailscale nor current Headscale is known to emit), and replacing
   `"Outside your tailnet"` with a vaguer heading like `"Matches requiring a full name or IP"` would make real
   shared-machine refusals less clear (while adding a third candidate bucket eats into the 1024-byte diagnostic cap).
   Website docs are already tracked in `website/docs-notes.d/tailscale-short-names.md`.

## Where the members differed

- **Q1:** All three members agreed unanimously and confidently from round 1 on Option B (qualifying the refusal wording
  for short names and directing to **Forget this host** via Remove), with only small or necessary limits. The best
  argument against was Option A (the combination of an unrecorded container host and a shared short name is rare, since
  Farhelm has recorded machines on successful container checks since November), which all three rejected because
  correcting an untrue promise is cheap.
- **Q2:** In round 1, Members A and B picked Option A (after checking Headscale's changelog and source) while Member C
  picked Option B (check what current self-hosted control servers emit before deciding, concerned that an own-tailnet
  machine on a username-embedding server could be falsely called outside your tailnet). In round 2, once A and B's
  verification that Headscale removed username-in-MagicDNS in 0.24.0 was shared, C moved from B to A, reaching unanimous
  confidence. The best argument against Option A is that self-hosted control servers other than Headscale were not
  audited and no live server was tested.
- **Q3:** Settled in round 3 after a chair correction to round 2's readout. In round 1, Members A and C picked Option A
  (nothing else needed), while Member B picked Option B with two items: (1) changing `"Outside your tailnet"` in
  `resolve_short` so a peer with a bare `dns_name` would not be mislabeled, and (2) restoring the dropped
  self-reported-hostname upgrade instruction in `releasing/changelog.d/tailscale-assigned-names.md`. In round 2, A moved
  from A to B for item (2) only and rejected item (1); B stayed on B but dropped item (2) and kept item (1) only; C held
  Option A, rejecting both. Because both A and B wrote `Option: B`, the script reported a majority for B, which the
  chair corrected to a three-way split (one vote each for item 1, item 2, and neither) and opened round 3. In round 3, A
  pointed out that release-time curation relies on the draft fragment and that the edit belongs in the same fragment Q1
  already touches, while C's objection persuaded B that softening `"Outside your tailnet"` for an unverified status
  shape would weaken real shared-machine refusals; both B and C converged with A on Option B for the draft release-note
  warning only, leaving the `"Outside your tailnet"` heading unchanged. The best argument against restoring the sentence
  was that release-time curation might recover the omission anyway and the app already explains the mismatch once a host
  fails.

## Members' answers

### Q1: A, first answer

#### As the user

I run containers on a machine a colleague shared with me through Tailscale, saved in Farhelm as `dev`. After an update
it stops connecting. The Hosts error tells me to use the full name. I try, and Farhelm refuses, saying that renaming the
machine to `dev` "makes it reachable again". I ask my colleague to rename it, and nothing changes. I'd be annoyed that
the advice could never have worked.

#### Decision

Correct the message now. For a host saved under a short name, it says renaming helps only if the machine is in my own
tailnet and Farhelm can tell which tailnet that is. Otherwise it points to **Forget this host**, reached through Remove,
and says that this drops Farhelm's records but leaves the machine alone.

#### Why

The refusal is the only guidance at a dead end, and it can waste another person's time too. The maintainer already chose
to correct untrue messages with the smallest fix. The rules and the draft release note already state this exception, so
only the app is wrong.

This needs a few words and a test update. Hosts saved under a full name can keep today's advice, because a rename can
restore those even in another tailnet. C adds a live lookup for a case the connection error in Hosts already explains.

#### What the user would still run into

- Forgetting loses Farhelm's records of the containers. This is necessary: Farhelm never learned which machine this was,
  so it can't confirm a new address. The maintainer accepted this.
- I must work out which case applies to me. That is avoidable with C, but small, because the connection error in Hosts
  says so.

#### Doubts

Few people will see this. Farhelm has recorded the machine at successful container checks since November.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

My container host stopped connecting after an update. Farhelm tells me to enter its full Tailscale name, then refuses
the edit and tells me to rename the machine instead. I could spend quite a while getting someone else to rename a shared
machine, only to find that nothing changed. I'd want to know what could actually restore access before giving up my
sessions.

#### Decision

Qualify the rename advice. Explain that restoring a saved short name can help only within my own identifiable tailnet,
and point me to **Remove** and its possible **Forget this host** offer as a last resort, explaining what I'd lose.

#### Why

The maintainer accepted the recovery gap separately from the planner's choice to keep the wording. Correcting the
promise follows the earlier decision on truthful messages.

The refusal knows the saved address but doesn't know why I'm changing it. Conditional wording is sufficient. Another
Tailscale lookup would introduce a wait and still couldn't establish which machine an unrecorded host originally used.

Keep the distinction between short and full names. A shared machine renamed back to its saved full name can still match.

#### What the user would still run into

If Farhelm temporarily cannot identify my tailnet, restoring that information may restore access. The message should
encourage retrying before abandoning anything.

Without an earlier machine and account to compare against, Farhelm cannot verify a replacement address. Forgetting loses
its records and leaves the remote resources alone. That is a serious consequence of the accepted recovery gap.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I have an older container host saved under a short Tailscale name for a machine shared from someone else's tailnet, and
Farhelm never recorded which machine and account it uses. After this update, the host stops connecting because short
names only work in my own tailnet. I open Host settings to replace the short name with the full Tailscale name shown on
the host card. Farhelm refuses the edit and tells me that renaming the machine in Tailscale "makes it reachable again,
as long as no other machine uses that name." I would waste time trying to arrange a rename that can never make a shared
machine's short name work, instead of learning right away that my only way out is **Forget this host**.

#### Decision

Update the refusal message so it states that renaming the machine in Tailscale only restores reachability for a machine
in your own tailnet (when Tailscale identifies your tailnet), and otherwise points to **Forget this host** via Remove.

#### Why

Error messages must tell the truth and never give advice that cannot work, matching the council's earlier ruling on
truthful messages. Qualifying the wording in `unrecorded_machine_message` (`crates/farhelm-helm/src/hosts.rs`) takes a
few lines and keeps the refusal instant. Checking Tailscale live inside `confirm_new_address` (Option C) would add an
external subprocess, timeout handling, and new failure paths to an instant refusal for a rare edge case where the host
card already explains why Tailscale rejected the name.

#### What the user would still run into

- An unrecorded container host saved under a shared machine's short name still cannot be migrated without **Forget this
  host**, which drops Farhelm's records while leaving containers on the machine. This is necessary because Farhelm has
  no recorded identity to verify a new address against.
- The message states the condition generally rather than checking Tailscale live to tell you which case applies.
  Removing this would take Option C's live Tailscale lookup, which is avoidable, but small because the host card already
  gives Tailscale's exact refusal reason.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I run my own Tailscale-compatible server and type `dev` for one of my machines. If Farhelm refused, I'd see a request
for the full name, enter it once and carry on. On a current Headscale server, I can't come up with a realistic situation
where this happens.

#### Decision

Leave it as it is. Short names work only inside your own network, and the full name always works.

#### Why

The open question can be answered now. Headscale's public changelog says version 0.23.0 (September 2024) stopped putting
usernames in machine names by default, with an option to turn them back on. Version 0.24.0 (January 2025) removed that
option and says: "Having usernames in magic DNS is no longer possible." Headscale is now at 0.29.

So the problem needs a Headscale server that is nearly two years old, or another control server that does the same. The
check that B proposes is therefore done for the server the brief names, and C would loosen a security check for software
that has moved on.

If it does happen, Farhelm refuses before connecting and asks for the full name. It never trusts the wrong machine.

#### What the user would still run into

On a very old Headscale server, some short names are refused and the full name must be entered once. This is avoidable
by loosening the match, but small: few people run such a server, and the message says what to enter.

#### Doubts

I read the changelog and did not test a live server. I did not check self-hosted servers other than Headscale.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I run my own Tailscale-compatible server and type `dev` for one of my machines. On a current Headscale server, it
connects. On a very old one, or some unusual service, I might be asked for the full name, enter it once and carry on.

#### Decision

Leave it as it is. Don't schedule an investigation. The full name always works, and short names keep meaning only
machines in your own network.

#### Why

The investigation C asks for has been done for the server the brief names. Headscale stopped putting usernames in
machine names by default in 0.23.0 and removed the option in 0.24.0. I have now also read its current code: a full name
is the machine name followed by the configured domain, with nothing in between.

What remains is an open search for some other server that might do this. No user has reported one, and Farhelm already
fails safely there by asking for the full name. If someone reports a current server that behaves this way, that would be
the time to look.

#### What the user would still run into

On a very old Headscale server, or an unknown service with the same habit, some short names are refused and the full
name must be entered once. This is avoidable by loosening the match, but small: few people would meet it, and the
message says what to enter.

#### Doubts

I read published code and release notes and did not test a live server. Other self-hosted services are unchecked.

#### What changed

Nothing in my choice. C's strongest point was that my own machines could be called outsiders. That needs usernames in
names, which current Headscale can't produce. C also wrote that if no current server does this, the answer becomes A.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I run my own Tailscale network for a team. I'd expect to enter a coworker's machine by its short name if that's how the
network identifies it. Having to enter the full name once would be mildly annoying. Signing in to the wrong machine
would be much worse.

#### Decision

Keep exact matching of the tailnet domain. Don't schedule further investigation into username-based names without
evidence of a current affected service.

#### Why

The concrete example in the brief is outdated.
[Headscale's configuration reference](https://github.com/juanfont/headscale/blob/main/docs/ref/configuration-options.md)
records the removal of the username option in 0.24. Its
[current name construction](https://github.com/juanfont/headscale/blob/main/hscontrol/types/node.go#L582-L605) combines
the machine name directly with the base domain when one is configured.

Farhelm's exact comparison therefore accommodates the current Headscale naming convention. Treating an extra domain
component as a username would require independent evidence that the machine belongs to the same network. A common parent
domain alone doesn't establish that.

#### What the user would still run into

An older Headscale installation with usernames enabled, or another service that uses that convention, may require a full
name or IP. Supporting it would require a reliable way to establish network membership across those domains.

This should affect few users given the removal of the setting from Headscale and the existing explicit-address
alternative.

#### Doubts

I checked Headscale's published implementation, without inspecting a live network. Other self-hosted services may behave
differently.

Option: A Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I run Headscale for my team and expect to reach a coworker's machine by its short name. Having to enter the full name
once would be mildly annoying. Signing in to the wrong machine would be much worse.

#### Decision

Keep exact matching of the tailnet domain. Don't schedule further investigation unless someone identifies a current
service affected by this problem.

#### Why

The investigation proposed in Option B has effectively been done for the service that prompted the question.
[Headscale's configuration reference](https://github.com/juanfont/headscale/blob/main/docs/ref/configuration-options.md)
records the removal of the username option in 0.24. Its
[current implementation](https://github.com/juanfont/headscale/blob/main/hscontrol/types/node.go#L582-L605) constructs
the machine name directly from the assigned name and base domain.

There's no identified current service that requires an exception. Supporting additional naming conventions safely would
require reliable evidence that machines under different domains belong to the same network.

#### What the user would still run into

Someone running an older Headscale installation with usernames enabled may have to enter a full name or IP. Supporting
that convention would require additional machinery to establish network membership. The inconvenience is small given the
age of the affected configuration and the available alternative.

#### Doubts

I haven't checked every self-hosted control server.

#### What changed

C's strongest argument was that checking upstream behavior is cheap and could settle the question. I agree. The upstream
evidence now addresses that concern. I see no reason to commission another investigation without a concrete example.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I run a self-hosted Tailscale control server (such as Headscale) and add one of my machines in Farhelm by its short
name. If my server embeds a username in machine DNS names—putting my own machines under one label while reporting a
shorter network domain—Farhelm would refuse short names even for my own machines and falsely tell me they are outside my
tailnet. Entering the full Tailscale name Farhelm shows would still work, so I am not blocked, but being told my own
machine is in another tailnet would be confusing.

#### Decision

Keep the current exact-suffix matching for now, and verify what current self-hosted Tailscale control servers (such as
Headscale) actually report in Tailscale status before deciding whether any change is needed.

#### Why

Nobody checked what current self-hosted control servers emit in `CurrentTailnet.MagicDNSSuffix`, `Self.DNSName`, and
`Peer.DNSName` (`crates/farhelm-helm/src/ssh/tailscale.rs`). If current versions no longer embed usernames in machine
DNS names, there is nothing to fix. If they do, a mismatch between `MagicDNSSuffix` and `Self.DNSName` would cause
Farhelm to reject even the user's own machines as "Outside your tailnet," which could potentially be fixed without
weakening cross-tailnet boundaries. Checking the upstream format first is cheap, changes no trust-boundary code today,
and avoids either closing a real bug blind (Option A) or scheduling work for an obsolete format (Option C).

#### What the user would still run into

- Until the check is done and any warranted follow-up lands, a user on a self-hosted server that embeds usernames in
  machine DNS names has short names refused and must enter the full Tailscale name shown in the error. Removing this (if
  current servers actually do it) would take adjusting how Farhelm determines the local suffix after the check. That is
  avoidable, but small because Farhelm fails closed, shows the working full name immediately, and official Tailscale
  users are unaffected.

#### Doubts

Whether any current self-hosted control server still embeds usernames in machine DNS names is unchecked; if none does,
this reduces to Option A.

Option: B Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I run a self-hosted Tailscale-compatible server such as Headscale and add one of my machines by its short name. On
current Headscale, machines do not have usernames embedded in their Tailscale names, so short names work just like on
Tailscale's own service. Only if I run an older server that still embeds usernames would Farhelm refuse the short name,
show me the full Tailscale name, and let me enter that once to connect.

#### Decision

Leave the exact-suffix matching as it is for good, with no further investigation scheduled unless a current self-hosted
control server is found to use embedded-username DNS names.

#### Why

The unknown that justified checking in round 1 is now answered: Headscale stopped embedding usernames in MagicDNS names
by default in 0.23.0 and removed the option altogether in 0.24.0, constructing `<node>.<base_domain>` directly in
current releases. Farhelm's exact suffix comparison in `crates/farhelm-helm/src/ssh/tailscale.rs` therefore works with
current Headscale as written. Scheduling an investigation for a retired format would waste effort, and loosening suffix
matching risks weakening the SSH host-key trust boundary for no demonstrated current user need.

#### What the user would still run into

- On a nearly two-year-old Headscale server with usernames enabled, or another self-hosted control server that embeds an
  extra label in machine DNS names, short names are refused and the user must enter the full Tailscale name Farhelm
  displays. Removing this would require loosening suffix matching with a reliable way to prove same-network membership.
  That is avoidable, but small because current Headscale no longer uses that format and entering the shown full name
  works immediately.

#### Doubts

No live self-hosted server was tested, and self-hosted control servers other than Headscale were not audited.

#### What changed

Changed from Option B to Option A. Members A and B verified from Headscale's release history and code that Headscale
removed username-in-MagicDNS formatting in 0.24.0, resolving the exact factual gap that was my only reason for picking
Option B.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I add a machine by its short name and it connects. If the machine belongs to someone else's tailnet, Farhelm tells me to
use its full name and shows it. If a machine was renamed, I'm told where to look and may see likely matches, marked as
unverified. Apart from the message in Q1, I found nothing that would leave me stuck or mislead me.

#### Decision

Nothing else is needed.

#### Why

I read the name matching, the refusal messages, the rules, the report and the draft release note.

- **Name matching:** it does what was agreed. A machine in another tailnet can't be picked by a short name or suggested
  as one of mine.
- **Help pages:** they don't mention the limit yet, but a note for the next docs refresh covers it, including the
  container exception.
- **Release note:** the landing report says it no longer states outright that a host saved under a name Tailscale
  doesn't show needs a new address. It still says that Farhelm shows where to find the current name. Release notes are
  edited before a release anyway, so this needs no separate work.

#### What the user would still run into

A host saved under the short name of a shared machine stops connecting until its address is edited once. This is
necessary: a short name can't safely say whose machine is meant, and changing the address automatically would mean
guessing which machine to trust. The message shows the name to enter where Farhelm knows it.

#### Doubts

Nobody tried this on a real tailnet with a shared machine. The tests use sample Tailscale output.

Option: A Confidence: confident Limits: necessary

### Q3: A, final answer

#### As the user

I saved a machine as `dev`, which is what it calls itself. Tailscale lists it as `dev-1`, because `dev` was taken. It
has worked for weeks. I update Farhelm and it stops connecting. The app helps me find the new name, but only after the
host is already down. I read release notes to learn about exactly this kind of change beforehand.

#### Decision

Put the warning back into the draft release note, as part of the Q1 fix: if you added a host under a name Tailscale
doesn't show for it, change its address to the name Tailscale shows. Schedule nothing else, and leave the "Outside your
tailnet" label alone.

#### Why

**Release note: yes.** C's argument is that the note gets rewritten before release anyway. I checked how that works.
Entries are written from these drafts, the drafts aren't reviewed when a change lands, and authors are told to err
toward including caveats. A warning missing from the draft can easily stay missing.

It also needs no separate work. Q1 corrects a change that hasn't reached a stable release, and the repository's rules
say such a fix edits the existing draft note. That is this same note, so the cost is a sentence or two in a file that
has to be opened anyway.

**Label: no.** It is wrong only when a network gives some machines full names and another a bare one. Nobody has named a
server that does this, and Headscale adds the domain to every machine or to none. B's wording would also make the
message vaguer for people with a machine that really is shared.

#### What the user would still run into

- Affected hosts need their address edited once. This is necessary, because any machine can call itself `dev`.
- If some server does mix full and bare names, a machine could be wrongly called an outsider. This is avoidable with
  different wording, but small: no such server is known, and the message still shows an address where there is one.

#### Doubts

Whoever writes the final notes might restore the warning without this. If the others still prefer to schedule nothing,
the loss is small, because the app explains the problem once it happens.

#### What changed

My choice is the same, but I now propose adding the sentence during the Q1 fix. B and C are right that it doesn't
deserve a follow-up of its own. Their argument that later editing covers it didn't hold up against the written process.
B's point about the label is correct about the code, but still lacks a situation in which a user would see it.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I saved a machine as `dev` because that's what it calls itself. Tailscale calls it `dev-1`. After updating, I want to
know why my previously working host stopped connecting and whether changing its saved address will preserve my sessions.

I'd also be confused if Farhelm told me a machine was outside my network when Tailscale simply didn't supply enough
information to tell.

#### Decision

Restore the explicit advice about previously saved, self-reported names in the release note. Also make the refusal
distinguish a machine whose network membership is unknown from one known to be outside my tailnet.

#### Why

The previous release fragment told affected users to change their saved address to Tailscale's assigned name. The
replacement gives that direct instruction for shared machines but leaves the other affected group to infer it. One
sentence would cover both, subject to Q1's exception.

There's a small wording issue in `resolve_short` too. If status contains both qualified names and a machine with a bare
assigned name, the latter fails `is_local` and can appear under “Outside your tailnet”. Its missing suffix establishes
uncertainty. A neutral heading such as “Matches requiring a full name or IP” would cover both cases without changing
selection.

The resolver otherwise implements the agreed distinction between assigned names and unverified suggestions. The website
correction already has a note for the docs refresh.

#### What the user would still run into

Users must verify suggested replacements themselves. A machine reporting the old name cannot establish that it is the
intended machine.

#### Doubts

I haven't established how often a control server supplies mixed qualified and bare names. The wording correction is
inexpensive regardless.

Option: B Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

I saved a host as `dev` because that's what the machine calls itself. Tailscale now lists it as `dev-1`. After updating
Farhelm, a previously working host stops connecting. I'd want the release notes to warn me about that change and explain
how to restore access.

#### Decision

Restore the explicit warning and address-change instruction for previously saved self-reported hostnames in the draft
release note. Leave the “Outside your tailnet” heading unchanged.

#### Why

The earlier release fragment explained a compatibility change that affects existing users. Its replacement explicitly
describes the remedy for shared machines but drops the equivalent instruction for machines whose reported and assigned
names differ. Restoring that information takes one sentence and gives the release editor the context needed to
communicate the change.

The misleading heading requires a network that supplies both qualified and bare assigned machine names. Nobody has
identified a current service that does this. Making the ordinary shared-machine explanation less specific would be a
poor tradeoff.

#### What the user would still run into

Affected hosts need an address correction because Farhelm cannot safely infer which machine the user intended.

A network supplying mixed qualified and bare names could still produce a misleading heading. A conditional heading would
fix that, but no affected service has been identified, and the suggested IP remains usable.

The website correction awaits its already scheduled documentation refresh.

#### Doubts

The release editor may independently recover the missing instruction.

#### What changed

A persuaded me that release curation cannot reliably recover factual context omitted from the draft. C persuaded me that
my proposed neutral heading would weaken useful guidance for actual shared machines to address an unverified case. I now
support only the release-note correction.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I add or use Tailscale hosts by short name, full name, or IP. My own machines resolve cleanly, shared machines from
other tailnets are refused with the exact full name or IP to enter, unknown local tailnets fail closed with candidates,
and unmatched names explain where to check in Tailscale while marking self-reported hostnames as unverified. Beyond the
refusal wording in Q1 and the untested self-hosted server case in Q2, nothing feels broken or missing.

#### Decision

Do nothing else for this plan beyond what Q1 and Q2 decide.

#### Why

Reviewing `25f4ceeb8` across `crates/farhelm-helm/src/ssh/tailscale.rs`, the updated contracts, and the report shows the
resolution logic, candidate caps, escaping, alias behavior, and tests are solid and match the agreed rules. The two
remaining leftovers from the report do not warrant separate work: the website docs gap is already tracked in
`website/docs-notes.d/tailscale-short-names.md` for the next docs refresh, and
`releasing/changelog.d/tailscale-assigned-names.md` is a draft fragment that release-time curation already rewrites.

#### What the user would still run into

- Until the next docs refresh, the website's host-management pages do not mention that short Tailscale names apply only
  to your own tailnet. Updating the docs immediately would avoid this, though repo workflow defers docs updates to the
  refresh; this is small because the refusal message itself states the rule and shows the address to enter.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I previously saved a host under its own hostname `dev`, while Tailscale lists it as `dev-1` because `dev` was already
taken. After updating Farhelm, that previously working host stops connecting. I want the release notes to warn me up
front that hosts saved under a name Tailscale does not show for them will stop connecting until I update their
address—just like the release notes already warn about shared machines from another tailnet.

#### Decision

Restore the explicit upgrade warning and example for hosts saved under a name Tailscale does not show for them in the
draft release note (alongside Q1's small follow-up), and leave the Tailscale resolver headings as they are.

#### Why

Member A's check of the diff in `releasing/changelog.d/tailscale-assigned-names.md` changed my mind on the release note:
that single fragment covers both unreleased changes, and the second PR accidentally dropped the explicit instruction and
`-1`/renamed example for self-reported hostnames. Release-time curation rewrites from the fragment, not from git
history, so it cannot be relied on to restore a dropped upgrade caveat. Restoring two sentences in the fragment
alongside Q1 costs almost nothing.

I still reject Member B's `"Outside your tailnet"` heading change in `Status::resolve_short`
(`crates/farhelm-helm/src/ssh/tailscale.rs`). Neither Tailscale nor current Headscale is known to emit mixed qualified
and bare single-label `dns_name` values, and replacing `"Outside your tailnet"` with
`"Matches requiring a full name or IP"` would make the error less clear for every real user hitting a shared machine.

#### What the user would still run into

- Hosts saved under a self-reported name or a shared machine's short name still need a one-time address edit (necessary:
  Farhelm cannot safely guess which machine to trust).
- Website host-management pages omit the own-tailnet short-name limit until the next docs refresh (avoidable, small;
  tracked by `website/docs-notes.d/tailscale-short-names.md`).
- A hypothetical status mixing qualified names with a bare single-label `dns_name` would still group that peer under
  `"Outside your tailnet"` (avoidable, small; no known control server emits this, and generalizing the label hurts real
  shared-machine refusals).

#### Doubts

None.

#### What changed

Changed from Option A to Option B (for the draft release note only, matching Member A). Member A showed that the second
PR erased the first PR's upgrade warning and `-1` example from the shared draft fragment, which release-time curation
would not know to put back. Member B's bare-`dns_name` heading change still did not persuade me because no real server
is known to emit that shape and the proposed wording weakens the real shared-machine error.

Option: B Confidence: confident Limits: small
