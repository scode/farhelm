# Should Farhelm always use what you typed or chose last, and never take it away?

- Outcome: confident
- Reserved: no
- Asked by: triage of 21 findings about typed text and choices that are lost, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Something you typed or picked is dropped, overwritten, or sent somewhere else, usually because something in the
background finished late. For example:

- You type a model name and click Launch without pressing Enter. The session starts with the model that was there
  before.
- You pick a template while the list of models is loading, then choose Guarded, so that the agent has to ask you. When
  the list arrives, the template is applied late, overwrites your choice and can switch the session back to YOLO, where
  the agent doesn't ask.
- You are writing to one agent in Japanese while another session launches. When it is ready, Farhelm switches to it, and
  the rest of your sentence goes to the wrong agent.
- You paste text with Windows line endings into the launcher's prompt. The field locks, and all you can do is clear it.
- You type a model name, switch apps to look up the spelling, and come back to an empty field.

Eight come up in ordinary use now and then. The rest are rare or very rare.

The choices were to fix all 21 (A), to fix the eight that ordinary use runs into (B), or to leave them (C).

## As the user

I type a model name, click Launch, and get a different model. I find out minutes later, after the agent has done work I
didn't want from it. Or I choose Guarded, so that the agent has to ask me, and a template that loaded late switches back
to YOLO, where it doesn't. I'm not going to check that again before I launch.

## Decision

Fix all 21. Your last choice wins, what you typed stays until you remove it, and Farhelm never moves you to another
session while you are writing.

What you would still run into:

- If you press Launch while a template is still waiting for the list of models, Launch waits too. This is necessary. If
  the list never comes, Farhelm says so.
- If you type a model name that isn't on the list and click Launch, Farhelm asks you to confirm the name with Enter
  first. This is necessary, because it could be half typed.
- You can add command-line options of your own for an agent. If you add one that Farhelm already passes, the launch is
  refused with an explanation. For Codex this is necessary, because it doesn't accept the same option twice. For OMP it
  is avoidable, and small.
- Pasted Windows line endings no longer lock the prompt. But a prompt from a saved template that contains hidden
  characters stays locked until you clear it. This is necessary, because such text can tell the agent something you
  can't see.

Fixing only the frequent ones was turned down because it leaves out the template that can switch approvals off again.

## Why

Starting an agent with other settings than the user chose is a real failure, and one of these undoes a safety choice
without the user doing anything. The fixes are mostly simple checks of what changed in the meantime, about 1,270 lines.

## Where the members differed

All three chose this in their first answers. One member would honor both an option of yours and Farhelm's own where the
agent allows it, by joining your instructions for OMP with Farhelm's. The best argument against it is that more than
half of these are rare.

## Members' answers

### A, first answer

#### As the user

I type a model name, click Launch, and get a different model. I'd find out minutes later, after the agent has done work
I didn't want from it. Or I choose Guarded, and a template that loaded late puts YOLO back. If half my sentence goes to
the wrong agent because I write Japanese, Farhelm feels broken for me every day.

#### Decision

Fix them all. My latest choice wins, and what I typed stays until I remove it. If a typed model matches one on the list,
Launch uses it. Otherwise Launch stops and asks, and keeps my text.

#### Why

This is basic trust in a form, and the maintainer agreed on December 24 that nothing typed is lost silently. B leaves
the template that can restore YOLO, which is a safety choice undone without the user acting. It also leaves a template
that is silently skipped when I launch. Rarity doesn't excuse either.

Several share one cause, late answers applied without checking what changed since, so one standard should cover them.

Where I give an option or instruction that Farhelm also sets, honoring both is better than refusing. Extra instructions
for OMP can be joined with Farhelm's, and a repeated Codex option can be passed once.

#### What the user would still run into

- **A short wait:** Launch waits while a picked template loads. That is necessary, because the template can't be applied
  correctly before the list arrives. If the list fails, Farhelm must say so and not wait forever.
- **An unknown model name** needs one more key press. That is necessary, because Farhelm can't tell a half-typed name
  from a custom one.

#### Doubts

The behavior of input methods and of repeated Codex options was read from code, not observed. The November ruling
accepted templates arriving during a press, but these are waits of seconds.

Option: A Confidence: confident Limits: necessary

### B, first answer

#### As the user

I pick a template, then deliberately change YOLO to Guarded. I might spend another minute writing the prompt. I'm not
going to check the permission setting again before launching.

If I'm composing a sentence in another session while I wait for a launch, I'd be alarmed to find the second half going
to a different agent.

#### Decision

Fix all 21. Honor choices in the order I made them, keep unfinished text through focus changes, and never launch with a
silently substituted setting or destination.

#### Why

A later edit is stronger evidence of intent than a late answer to an earlier request. That matters especially for
permissions.

Today a waiting template can overwrite edits when its catalog arrives, or disappear entirely if Launch gets there first.
The latter is explicitly specified. I'd change both behaviors together. Preserve later edits and show any conflict that
needs resolving before launch.

Use an unambiguous typed model on Launch. Keep ambiguous or invalid text editable and explain what's needed. Count
composition as typing for every automatic focus change. A quick launch should keep the folder choice it started with.

Only my own launches should age my recent setups. Agent-created sessions currently consume places in that history even
though they can't contribute a setup.

#### What the user would still run into

A template may need information that hasn't arrived. Waiting for it, or explicitly cancelling it, is necessary. If two
choices genuinely conflict, Farhelm may need me to resolve them.

An option Farhelm must supply itself can still be refused with an explanation.

#### Doubts

None. This doesn't require saving unfinished launcher drafts across quitting the app.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

I type a model name in the launcher and click Launch without pressing Enter, and Farhelm starts the session on the old
model without a word. I pick a template while models load, deliberately switch permissions to Guarded, and when the list
arrives the template silently flips it back to YOLO. I type in Japanese in one agent while another session launches, and
Farhelm steals focus mid-sentence so the rest goes to the wrong agent. I paste text with Windows line endings or a
joined emoji into the initial prompt and the box locks read-only so I have to clear and retype everything. I Alt-Tab
away to check a model spelling and come back to a blank field. My last explicit choice and typed text should always be
respected.

#### Decision

Fix all 21 findings so Farhelm always honors your latest choice and typed text, keeps focus where you are typing, and
never silently overwrites settings or drops what you entered.

#### Why

Option B would leave 13 bugs that include clear safety and permission regressions: a late-arriving template silently
reverting Guarded back to YOLO, launching while a Guarded template is still loading and starting in YOLO instead, a
checkout-tab detour dropping the machine-identity check so an agent starts on the wrong machine, Farhelm silently
overriding a user's custom OMP system prompt instructions, a refused Settings save pulling focus onto another page where
Space toggles an instant-save switch, and clicking a session redirecting a pending quick launch to the wrong folder. All
21 together are roughly 1,270 lines, mostly adding straightforward edit/generation checks, normalizing pasted `\r\n`,
and refusing duplicate flags visibly.

#### What the user would still run into

- Pressing Launch while a chosen template's model list is still loading must briefly wait or ask you to wait until it
  loads, rather than silently launching without the template (necessary: the remote catalog has not arrived yet).
- Genuinely hidden unsafe formatting characters loaded from an existing template still show escaped and read-only until
  cleared (necessary: security against deceptive template text).
- Custom Codex flags that collide with flags Farhelm must pass are refused with an explanation instead of breaking
  startup (necessary: Codex rejects duplicates).

#### Doubts

None.

Option: A Confidence: confident Limits: necessary
