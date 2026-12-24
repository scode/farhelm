# Must a question or approval show everything you're agreeing to, or say what it isn't showing?

- Outcome: confident
- Reserved: no
- Asked by: triage of the review feedback queue's highest-priority findings, 2026-12-24
- Commit: c755f4a1f0471669c576790a45e0dabbacaa4531
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

Farhelm asks you before an agent starts a session, before something is deleted, and before a host is set up. In eleven
cases part of what you agree to is hidden, cut off or not mentioned. For example:

- An agent asks to start a session with a long message. The card shows six lines and looks complete.
- In a short window, the message the agent wants to send is out of view, with nothing to say it exists.
- A session's long title pushes the words "the whole sandbox is deleted" out of view.
- Importing settings can let agents act without asking, and the question doesn't say so.
- Farhelm runs agents on your other machines through a remote login. Some Linux machines stop all your programs when
  your last login ends, which can happen when you close your laptop. Farhelm's setup tries to prevent that, but when it
  can't, it doesn't warn you that your agents may stop. Using such a machine to run containers doesn't warn you either.

The other six are similar: a permission request's answers outside the window, characters that don't show, long Hebrew or
Arabic lines drawn outside their box on Linux, a deletion that skips Trash, and two more warnings that leave something
out.

The choices were to leave them all (A), to fix only the six where text is hidden (B), to fix all eleven (C), or to also
keep Allow disabled until you had scrolled through everything (D). A Linux setting keeps programs running after logout.
In the first version of C, Farhelm turned that setting on by itself whenever it checked whether a machine can run
containers.

## As the user

An agent asks to start a helper session. I skim the card, it looks complete, and I press Allow. I would be angry to
learn later that there were 30 more lines. If closing my laptop can end every agent on a server, I want to know before I
rely on it. I don't want to be made to scroll through every familiar command.

## Decision

Fix all eleven. Approvals say what is out of view, such as "24 more lines" or "sends a first message", and warnings name
the full consequence. Allow is never held back.

The first version of C was changed in one way. When a machine you use for containers may stop your sessions at logout,
Farhelm warns you and offers to turn on the setting that prevents it, but never does so by itself. Ordinary host setup
already lists that step before you agree to it, and now also says what happens if it fails.

What you would still run into:

- Some machines still end sessions at logout, because their administrator decides that. This is unavoidable, and Farhelm
  tells you what to ask for.
- You can still allow something without reading all of it. Making you scroll wouldn't prove that you read it, and would
  slow down every long approval.
- When you delete a session in a sandbox, its files are erased instead of going to Trash as they do on an ordinary host.
  A trash inside sandboxes would avoid that. Sandboxes are meant to be thrown away and the question now says so, so few
  people should mind.
- Long Hebrew or Arabic lines on Linux become readable, but their parts may appear in the wrong order until a proper
  fix. No Linux app is released yet, so nobody meets this today.

## Why

A question is only worth asking if you can see what you are agreeing to. The likeliest case, a long message cut off
without a sign, happens in ordinary use. Most of the fixes are one sentence or one shared marker, roughly 900 lines in
all.

The check of container machines runs in the background each time the new-session dialog opens, including for machines
where nothing was ever set up. The setting affects everything running under your account there and stays on afterwards.
Ordinary host setup lists that change before you agree to it, so a container machine deserves the same.

## Where the members differed

All three wanted all eleven fixed without holding back Allow. They differed on the logout setting. B asked for an
explicit choice from the start. A first had Farhelm change it when a container starts, and C had it done by the check.
Both moved to B's position, A because a saved template can start a container without showing anything. A kept the letter
C and the others chose "other", but all three decided the same thing, so the chair counted them as agreed.

One detail is still open. When a permission request's answers are off the window's edge, A would narrow the sidebar so
that can't happen, and B leans that way. C would keep today's layout and scroll the answer into view. Nobody saw
sessions end at logout, so the warnings should say "may".

## Members' answers

### A, first answer

#### As the user

An agent asks to start a helper session. I skim the card, it looks complete, and I press Allow. I'd be angry to learn
later that there were 30 more lines, or a first message I never knew existed. Agents write long messages, so this is
ordinary use. Likewise, if closing my laptop can end every agent on a server, I want to know before I rely on it. I
don't want to be forced to scroll before I can answer.

#### Decision

Fix all 11. Approvals say what's out of view ("24 more lines", "Sends a first message"), and warnings name the full
consequence. Allow is never held back.

Three cases differ in how:

- **Off-window answers:** the sidebar narrows to fit, so the session is never pushed outside the window.
- **Container hosts:** checking a host only reads the logout setting. Farhelm tries to change it when I start a
  container there, and warns me if it can't.
- **Uninstalling a stopped host:** it warns and lets me continue.

#### Why

A question is only worth asking if I can see what I'm agreeing to. Most fixes are a sentence or one shared marker.

- The sidebar always has room to narrow, even in the smallest window. That removes the cause instead of guarding a few
  keys. It changes a deliberate rule that narrow windows scroll sideways.
- The container check runs in the background, so changing account settings there would be a surprise.
- D slows every long approval and doesn't prove anyone read it.

#### What the user would still run into

- Some hosts still end sessions at logout. Necessary: their administrator decides that.
- Deleted sandbox checkouts still skip Trash. Nothing fundamental requires it. A trash inside sandboxes would remove it,
  but sandboxes are disposable and I'm told first.
- Until the proper fix, wrapped Hebrew or Arabic lines may appear in the wrong order on Linux, where no app is released.

#### Doubts

Nobody has watched sessions end at logout, so the warning should say "may". Whether macOS mishandles Hebrew and Arabic
is unchecked.

Option: C Confidence: confident Limits: small

### A, final answer

#### As the user

An agent asks to start a helper session. I skim the card, it looks complete, and I press Allow. I'd be angry to learn
later about 30 more lines, or a first message I never knew existed. If closing my laptop can end every agent on a
server, I want to know beforehand. I'd also want to know before Farhelm changes how my account on that server works.

#### Decision

Fix all 11. Approvals say what's out of view ("24 more lines", "Sends a first message"), and warnings name the full
consequence. Allow is never held back.

Three cases differ in how:

- **Container hosts:** checking a host changes nothing. If containers there may stop at logout, Farhelm says so and
  offers one button to keep them running, used once per host. I can start a container without pressing it.
- **Off-window answers:** the sidebar narrows to fit, so the session is never pushed outside the window.
- **Uninstalling a stopped host:** it warns and lets me continue.

#### Why

A question is only worth asking if I can see what I'm agreeing to. Most fixes are a sentence or one shared marker.

- Host setup lists the logout change before I agree. A container host may never have been through setup, so it deserves
  the same courtesy.
- Narrowing the sidebar removes the cause instead of guarding a few keys. It does change a deliberate rule that narrow
  windows scroll sideways.
- D slows every long approval and doesn't prove anyone read it.

#### What the user would still run into

- Some hosts still end sessions at logout. Necessary where the administrator refuses the change. Elsewhere it happens
  only if I ignore the warning.
- Deleted sandbox checkouts still skip Trash. A trash inside sandboxes would remove this, but sandboxes are disposable
  and I'm told first.
- Wrapped Hebrew or Arabic lines may appear in the wrong order on Linux until the proper fix. No Linux app is released.

#### Doubts

Nobody has watched sessions end at logout, so the warning should say "may". Whether macOS mishandles Hebrew and Arabic
is unchecked.

#### What changed

I had Farhelm change the logout setting when a container starts. B's point about an explicit choice is better. A
template can start a container without showing me anything, so that change could happen unseen, which is the very
problem this question is about. The best argument against is that people may ignore the warning, but one button per host
is little to ask.

Option: C Confidence: confident Limits: small

### B, first answer

#### As the user

An agent asks to start another session. I recognize the folder and command and press Allow. Later I discover it also
sent instructions I would have refused. I had no reason to scroll.

Another evening I start a long job remotely, close my laptop and come back to a dead session. Knowing that Farhelm
starts at login wouldn't have told me to expect that.

#### Decision

Fix all eleven cases. Make every approval readable, mark hidden content, name first messages up front, keep destructive
consequences visible and accept answer keys only for visible choices. Warn about logout risk and offer to fix it, but
require an explicit choice before changing a container host's login behavior.

#### Why

I should be able to tell what deserves a closer look. Making me scroll through every familiar command would add a
recurring chore without establishing that I read it.

The import question should identify the permissions and automatic commands the file enables. Delete should explain what
permanently disappears. Uninstall should disclose when surviving agents couldn't be checked.

One important departure from C is that opening New Session refreshes container checks in the background, including on
machines where Farhelm was never installed. Opening that dialog shouldn't change how my account runs after logout.

#### What the user would still run into

Long requests still need scrolling. A finite window requires that. If the host refuses to keep services running after
logout, Farhelm should keep the warning visible wherever I choose that host and explain how an administrator can fix it.

#### Doubts

The precise Linux rendering failure and logout behavior weren't demonstrated here. The warnings should describe a risk,
without claiming every affected host will stop its sessions.

Option: other Confidence: confident Limits: necessary

### B, final answer

#### As the user

I open New Session to start a local agent. I wouldn't expect that to change anything on my remote machines.

Even when I deliberately start a container, I haven't decided that every service running under my account should be able
to keep running after logout. I'd want Farhelm to explain why that matters and offer to enable it.

#### Decision

Fix all eleven cases without requiring scrolling before Allow. Keep container host checks read-only. When I choose an
affected host, offer to enable persistence, explain its account-wide effect, and let me continue without it after seeing
the risk.

#### Why

Ordinary host setup already has the right pattern. It lists the change among the steps I authorize. Starting a container
could offer the same choice alongside the existing launch controls, without another dialog.

Changing the setting automatically at launch would serve Farhelm's durability promise, but it would also change the
behavior of unrelated services. That's a broader decision than starting one container.

#### What the user would still run into

An administrator may prohibit persistence. Farhelm should explain that sessions may end at logout and keep that warning
visible on subsequent launches.

Long approvals still require scrolling to read in full. A finite window requires that. The user can still choose to
approve without reading everything.

#### Doubts

The precise Linux logout behavior and right-to-left rendering on macOS remain unverified.

#### What changed

A's suggestion to wait until container launch avoids changing unused hosts. It doesn't resolve the account-wide
consequence. The ordinary setup precedent strengthens my preference for explicit consent. I also favor A's suggestion to
keep the session pane inside the window wherever possible.

Option: other Confidence: confident Limits: necessary

### C, first answer

#### As the user

An agent asks to start a session with a long command or prompt. The box looks complete at six lines—or the first message
sits below the fold with no hint it exists—so I press Allow without knowing there was more. Deleting a sandbox session
with a long title squeezes the warning out of view while Delete is focused. When I import settings, delete a sandbox
checkout expecting Trash, uninstall a stopped host, or set up a Linux host whose sessions die at logout, I expect
Farhelm to tell me what I am agreeing to.

#### Decision

Apply one rule to all 11 cases: every approval and confirmation either shows everything you are agreeing to or clearly
marks what is hidden or unchecked. Approval boxes and cards mark overflow and state in the header when a first message
is included; delete warnings never shrink behind titles; off-window permission answers cannot be triggered by keys;
invisible characters outside real emoji are revealed; right-to-left text stays visible; import reports the trust,
permissions, and checkout commands the file actually enables; sandbox delete notes Trash is skipped; offline uninstall
warns surviving sessions may end (and fixes its misleading stop advice); and host setup plus the container check warn
when logout ends sessions, trying to enable lingering first for containers.

#### Why

Approving unseen text or losing work without warning breaks basic trust. Option B leaves five cheap, high-value warnings
broken—especially Linux logout killing sessions, which contradicts Farhelm's core durability promise. Option D's
scroll-to-unlock gate slows keyboard power users on every long approval and invites click-fatigue.

Option C's ~900 lines are small, local fixes using existing patterns: the shared scrollbar component, `ImportSummary`'s
inspection disclosure already used for tunnels, and `host_text` escaping.

#### What the user would still run into

- A Linux host whose administrator refuses lingering still ends sessions at logout; this is necessary OS policy, and
  Farhelm gives the admin command.
- A hurried user can still allow past an overflow cue (intentional tradeoff against Option D; small).
- Making right-to-left text visible via isolation on Linux leaves wrapped lines reversed until GPUI wraps in text order
  before a Linux release (small while Linux is unreleased).

#### Doubts

macOS right-to-left rendering wasn't checked; if CoreText shares the same glyph order, proper wrapping is needed sooner.
Container teardown at Linux logout rests on systemd behavior rather than a live run.

Option: C Confidence: confident Limits: small

### C, final answer

#### As the user

An agent asks to start a session with a long command or prompt. The box looks complete at six lines—or the first message
sits below the fold with nothing saying it exists—so I allow text I never saw. Deleting a sandbox session with a long
title squeezes the warning out of view while Delete is focused. When I import settings, delete a sandbox checkout
expecting Trash, uninstall a stopped host, or use a Linux host whose sessions die at logout, I want Farhelm to tell me
what I am agreeing to—and not silently alter my Linux account settings in the background just because I opened New
Session.

#### Decision

Fix all 11 cases without holding back Allow. Approvals mark overflow and say in the header when a first message is
included; delete warnings never shrink behind titles; off-window permission answers cannot be triggered by keys (and
scroll into view instead); invisible characters outside real emoji are revealed; right-to-left text stays visible;
import reports the trust, permissions, and checkout commands the file enables; sandbox delete notes Trash is skipped;
offline uninstall warns surviving sessions may end and fixes its misleading stop advice; and host setup warns when
logout may end sessions. For container hosts, the background check only reads the logout setting and warns when it is
off; Farhelm enables lingering only after the user explicitly chooses to, and keeps warning with the administrator's
command if it stays off.

#### Why

Approving unseen text or losing work without warning breaks trust, while Option D's scroll gate slows keyboard flow on
every long approval.

Keeping the container check read-only avoids surprising account mutations whenever New Session opens. Requiring an
explicit one-time choice beats enabling lingering silently on container launch (Member A): lingering persists across
container deletion and uninstall, and ordinary host setup already discloses it beforehand. For off-window answers,
checking window bounds and scrolling into view preserves the existing horizontal-scroll layout rule (`R-3WZ1J`).

#### What the user would still run into

- A Linux host whose administrator refuses lingering still ends sessions at logout (necessary OS policy; Farhelm gives
  the admin command).
- A hurried user can still allow past an overflow cue (intentional tradeoff against Option D; small).
- Isolating right-to-left text on Linux leaves wrapped lines reversed until proper wrapping lands before a Linux release
  (small while Linux is unreleased).

#### Doubts

macOS right-to-left rendering wasn't checked, and container teardown at Linux logout wasn't observed live, so warnings
should say sessions "may" end.

#### What changed

Changed from Option C to `other` on container-host lingering. Members A and B rightly flagged that the container probe
runs in the background every time New Session opens, so it must never mutate account settings. Between A (enable
silently at container launch) and B (explicit choice), B matches how ordinary host setup already gets consent for a
persistent account change.

Option: other Confidence: confident Limits: small

## Maintainer review

> Yeah, I pretty much agree with the reasoning here. If you're getting an approval card, the whole point of it is to
> certify that what you're looking at is what you are agreeing with. Having the agreement imply that you're agreeing
> with something you're not being presented makes no sense. That is essentially a false agreement.

In triage the maintainer chose to fix all eleven, with the logout setting changed only when the user chooses it.
