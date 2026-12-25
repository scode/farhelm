# Should Farhelm refuse to save something that can never work?

- Outcome: confident
- Reserved: no
- Asked by: triage of 8 findings about settings that can never work, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

An editor accepts something that can't work, and you find out only later. It can be a template (saved settings for
starting sessions), a wrapper command (one that Farhelm puts in front of the agent's own) or the dictation key. Then
every launch is refused, or the key does something else. For example:

- You mistype a template's repository. It saves, and every launch from it is refused.
- You point a template at a new sandbox but leave a folder set. It saves, but can never launch, because new sandboxes
  start in the home folder.
- An agent creates a template named “web/api”. The app can neither change nor delete it.
- Your wrapper command has more than about 60 words. It is accepted, and every launch fails with a message about
  something else.

Three come up in ordinary use now and then, and the rest are rare. Each fails every time once it is saved.

The choices were to fix all eight (A), to fix the three that ordinary use runs into (B), or to leave them (C).

## As the user

I set up a template once and rely on it for weeks. If I got the repository wrong, I want to hear it while I'm looking at
the field, not when I'm trying to start work. A template that I can neither change nor delete would really annoy me.

## Decision

Fix all eight. The editor refuses what can never work and says why at the field, which includes new names with a slash.
Existing templates like “web/api” can be deleted in the app, but not renamed or changed there. If renaming a template
fails halfway, which leaves two copies today, saving again finishes it, unless one of them was edited in the meantime.

The editor still saves a template that is merely incomplete, because you can apply several templates to one launch, and
another may fill in the rest.

What you would still run into:

- A template that was fine when you saved it can fail later, because a repository or a model is gone. This is necessary.
- Templates already saved with a mistake still fail at launch, with the reason, until you edit them. This is avoidable
  by marking them in the list, and small.

## Why

Each of these fails every time once it is saved, and Farhelm already knows the reason when you launch. All eight are
about 360 lines, and the maintainer had decided two similar cases the same way.

## Where the members differed

All three chose this in their first answers. One member wants names with a slash, such as “web/api”, to simply work. The
others only want existing ones to be repairable. Nobody argued for leaving any out.

## Members' answers

### A, first answer

#### As the user

I set up a template once and rely on it for weeks. If I pasted the repository's full web address, I want to hear that
while I'm looking at the field, not later when I'm trying to start work. A template that I can neither change nor delete
would really annoy me.

#### Decision

Fix them all. The editor refuses what can never launch and says why at the field. Names with a slash should simply work,
so "web/api" can be saved, renamed and deleted like any other.

#### Why

These mistakes fail every time, and Farhelm already knows the reason at launch. Asking earlier is cheap: about 360 lines
for all eight. The maintainer made the same choice for a custom agent's template that could never launch.

"web/api" is a sensible name. It fails only because the app puts the name into an internal address that refuses slashes.
Templates that are already stuck need a way around that anyway, and the same way can serve every template. Banning the
character would keep a limit for no reason the user could guess. The long wrapper command is similar: count it against
its own limit, and it works.

The editor should refuse only what can never work. A template that is merely incomplete must still save, because another
template can fill in the rest.

#### What the user would still run into

- **Templates already saved with a mistake** still fail at launch, with the reason, until edited. That is avoidable by
  marking them in the list. It is small, because the launch message is clear and one edit repairs it.

#### Doubts

Allowing slashes may cost a little more than banning them. If it proves awkward, refuse new ones with a clear sentence
and still let existing ones be renamed and deleted.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I save a template because I want to use it repeatedly, often from a shortcut. If the first launch tells me the
repository address was invalid all along, I'd wonder why the editor accepted it.

I'd be more concerned if an agent created a template I could see but couldn't remove, or if retrying a failed rename
told me I'd taken my own name.

#### Decision

Fix all eight. Refuse choices that are already known to be unusable, explain the problem beside the choice, and keep
partial templates useful. Let me repair or delete existing entries and finish interrupted renames safely.

#### Why

There's a useful distinction between a missing choice I intend to supply later and two choices that can never work
together. A template containing only an effort level is useful. A new sandbox with an incompatible folder isn't.

The repository parser and agent capabilities already provide much of the answer. Apply consistent name rules wherever
templates are created, while keeping existing names readable and removable.

The wrapper limit is particularly misleading. Farhelm permits 256 wrapper words and then counts them against a separate
64-element resume limit. Give the wrapper its advertised allowance independently. Reserve Undo and Redo when choosing
dictation shortcuts.

#### What the user would still run into

A properly formed repository name can refer to a repository I can't access. A command can disappear from a host. A
partial template can conflict with another one I apply later. These depend on information unavailable at save time or
facts that can change. Explain them when they arise.

#### Doubts

None. Retrying a rename mustn't overwrite a different template someone edited in the meantime.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

I build a template, mistype the repository name, leave a folder filled in on a new sandbox, pick a new sandbox before
recipes finish loading, switch an agent with a model over to Grok Build, or write a long wrapper command. Farhelm saves
it cleanly—then every single launch from that template fails, sometimes with a confusing message about a "resume command
limit" I never wrote. Worse, if an agent creates a template named `web/api`, I can neither edit nor delete it in the
app; if a rename fails halfway, two copies exist and Save refuses to finish it; and if I bind dictation to Cmd+Z, Undo
stops working in prompts. Catching guaranteed failures at save time saves frustration every time after.

#### Decision

Fix all 8 findings so editors refuse settings that can never work with a clear reason (or remove mismatched limits),
interrupted renames can recover, and already-stuck templates can be deleted.

#### Why

Every one of these 8 is a deterministic failure—once saved, it fails 100% of the time—and the launch path already knows
every rule involved. Option B saves barely 220 lines while leaving behind a permanent rename wedge, a dictation binding
that silently breaks Undo, a 256-word wrapper limit that secretly fails past ~60 words, and two template forms that save
unlaunchable combinations. All 8 together take roughly 360 lines with minimal complexity and match earlier maintainer
rulings to reject unlaunchable templates at save time.

#### What the user would still run into

- A valid template can still fail at launch if external state changes later—such as a deleted recipe, a removed model,
  or a renamed repository (necessary: external state can change after saving).
- Intentionally partial templates meant to stack with another template remain allowed, since they can work when combined
  (necessary for stacking).

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

## Maintainer review

> Yeah, these are just basic UX issues, and unless there is extreme complexity, we should just fix them. Sounds like we
> don't need any extreme complexity in this case.

In triage the maintainer chose to fix all eight. The option has the editor refuse new names with a slash.
