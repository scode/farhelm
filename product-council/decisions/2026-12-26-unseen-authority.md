# When should a less restricted launch or lasting permission require a deliberate choice?

- Outcome: tentative
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `always-allow-hides-fleet-reach.md`, `enter-launches-yolo-past-warning.md`,
  `unticked-approvals-follow-last-mode.md`, `consent-text-toggles-switch.md`, `quick-launch-inherits-last-approvals.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-26

## The question

When should a less restricted launch or lasting permission require a deliberate choice? On Oct 14 you wanted escalation
hard to miss while preserving visible launcher memory. On Dec 24 you kept ordinary Enter launches.

## As the user

A single key or click can grant more authority than the user saw. A shortcut can inherit an unrelated launch’s
permissions or wrapper.

## Decision

Explain grants, revocation and omitted fields. Keep explanatory text outside switches. Pause for hidden risk increases,
including omitted approvals that become YOLO when safer choices exist, and inherited wrappers. Reuse existing permission
questions. Keep explicit choices and safer defaults fast.

## Why

A shortcut should not silently change authority. Deliberately delegated defaults and agents with only one possible mode
still require the user to understand what they chose.

## Where the members differed

Two initially accepted the listed approach. The third identified a risky agent default. All converged on narrower
pauses, with two also guarding previously unseen wrappers on Enter. The maintainer's options were expanded after debate
to include Cover risky defaults too and Pause unseen increases only.

## Members' answers

### A, first answer

#### As the user

I press "Always allow from build-box" to stop small interruptions, and don't realize I've covered every machine. I click
in a paragraph to read it, and it turns on folder trust. I press my "daily" key and the agent starts inside yesterday's
production-credentials wrapper. I'd want to know before each of these. I'd also be annoyed if my fast launches became
slow.

#### Decision

Do all five, with the pauses kept narrow:

- **Always allow (11):** say it covers all hosts and templates, and where to turn it off.
- **Save as template (41):** say what an unticked approval mode will follow.
- **Switches (50):** only the title and the switch respond to clicks.
- **Enter (39):** if it triggers the red "Permissions changed" banner, it selects the agent and stops. The next Enter
  launches.
- **Template keys (57):** if a riskier mode or a wrapper would come from my last launch, show New and name it. Saving it
  in the template restores one-key launching. If the host's YOLO question will already appear, the mode alone doesn't
  need New.

#### Why

You asked for the banner to be very hard to miss, and here it can't be seen at all. Other Enter launches stay as they
are. New already shows the remembered mode, but a template key shows nothing, so launcher memory works unseen there.

#### What the user would still run into

- Choosing a YOLO-only agent first in a fresh form still launches at once if I turned the host's question off. This is
  avoidable by pausing there too, but that would slow every such launch. It's small, because that agent always runs this
  way.
- Enter on an agent can still load its remembered wrapper unseen. This is avoidable with another pause. It's small,
  because it's the wrapper I last used with that same agent.
- Some template keys open New until I save the missing choice. This is avoidable by using the agent's defaults, but that
  would silently drop a wrapper I rely on. It's small, because one save per template settles it.

#### Doubts

People who always use YOLO or a wrapper will notice the template change most. You earlier accepted remembered YOLO, so
57 could reasonably go the other way.

Option: A Confidence: unsure Limits: small

### A, final answer

#### As the user

If I saved a choice, or picked an agent that only works one way, I want it to start when I press the key. If a shortcut
would skip approvals or run inside a wrapper because of something I launched yesterday, I want to see that first. New is
different: I expect it to start from what I used last, as long as it shows me.

#### Decision

Do all five. For 11, 41 and 50, explain a grant's real reach and how to undo it, explain missing choices, and keep help
text outside the switches.

For 39 and 57, the rule is: **pause only for added risk I neither chose nor was shown.**

**Starts immediately**

- Shortcuts whose template sets the mode, including "use the default", or whose agent only has YOLO, provided no wrapper
  is inherited.
- Shortcuts where the missing mode comes out Guarded or safer, again with no inherited wrapper.
- Enter on a permission mode, or on Launch.
- Enter on an agent when the mode is no riskier than the form showed.
- Enter on a YOLO-only agent as the first pick in a form where I haven't chosen a mode.

**Pauses once**

- A shortcut with a missing mode that comes out as YOLO, on an agent with safer modes: opens New.
- A shortcut that would inherit a wrapper: opens New and names it. Saving that wrapper, or "none", in the template ends
  this.
- Enter on an agent that triggers the red banner, or that has safer modes but would get a riskier one than the form
  showed. The next Enter launches.

If the host's YOLO question will appear, it replaces the pause for a YOLO launch, but not for an inherited wrapper.

New keeps its memory. An agent's help, which already appears on keyboard focus, should also name its remembered wrapper
or say that it always runs in YOLO.

#### Why

A shortcut hides everything, and its pause ends for good once I save the choice. Pausing Enter for wrappers would never
end, because New has nowhere to save "yes, always".

#### What the user would still run into

- Shortcuts with missing choices open New until I edit the template. This is avoidable by launching unseen, which is the
  problem itself. It's small, because it takes one edit.
- If I press Enter before an agent's help appears, its remembered wrapper or YOLO-only mode can still start unread. This
  is avoidable with a pause every time. It's small, because it's that agent's last wrapper or only mode.
- A shortcut may start in a safer mode than last time and wait for me, or without a wrapper it used before. This is
  avoidable by pausing there too. It's small, because saving the choice fixes it.

#### Doubts

People who always use YOLO with the host question off will have to edit several templates. You may prefer to keep those
shortcuts instant.

#### What changed

C pointed out that templates for YOLO-only agents can't store an approval mode at all. I checked, and it's true, so
pausing those shortcuts could never be settled. That confirms keeping them immediate.

B's best argument is that a wrapper can change credentials even when the mode stays the same. It persuaded me that Enter
shouldn't hide the wrapper, so I added it to the agent's help. It didn't persuade me to pause, because regular wrapper
users would pay an extra keypress every time. I also still wouldn't pause for safer modes, since they add no risk.

Option: other Confidence: unsure Limits: small

### B, first answer

#### As the user

I save a shortcut while New shows Guarded. Tomorrow I use YOLO for one job, close Farhelm, and come back to my usual
shortcut. I expect to know before it starts if it will skip approvals or use a wrapper that gives it production
credentials.

Likewise, allowing an agent to rename a session shouldn't leave me guessing whether I've also authorized it to delete
sessions elsewhere. Reading a warning shouldn't grant permission.

#### Decision

Adopt A, extending it to shortcuts where an omitted permission falls back to YOLO on an agent offering safer choices.
Show the actual permission and wrapper before an unseen increase takes effect, while keeping ordinary Enter and
explicitly configured shortcuts fast.

#### Why

The distinction between remembered and default permissions matters. A Goose shortcut can inherit Approve, then revert to
its YOLO default after an unrelated Guarded launch clears permission memory. Checking only inherited nondefault modes
misses that case.

Compare Enter's result with what was shown, including the first agent and switches from a shell. Allow a fresh Enter
after showing the change. Keep deliberate permission choices immediate.

Explain omissions when saving and editing templates. Show lasting grants' reach and revocation path before consent,
distinguishing ordinary hosts, confined environments and links. Keep explanatory paragraphs outside switch targets and
accessible to screen readers.

#### What the user would still run into

Some shortcuts will open New repeatedly until the user saves the intended permission and wrapper, including an explicit
empty wrapper. Remembering separate consent for changing defaults could spare a keypress, but would make the shortcut
harder to predict. Fixed setups retain their speed.

#### Doubts

Whether to interrupt shortcuts inheriting a _more restrictive_ mode is debatable. I'd favor showing it because it can
also change whether unattended work completes.

Option: other Confidence: unsure Limits: small

### B, final answer

#### As the user

My Goose shortcut asked before acting yesterday. Today it skips approvals because I ran another agent in between. I want
to know before that happens. If I explicitly chose Goose's default, though, I expect Farhelm to honor it.

I also want to see when yesterday's production credentials will accompany today's launch, even if I'm choosing the same
agent.

#### Decision

Fix all five. Explain lasting grants and revocation, explain omitted template fields, and restrict consent switches to
their titles and controls.

- **Shortcuts:** Keep explicit modes, explicit delegation to the agent's default, YOLO-only agents and inherited safer
  modes immediate. Show New when omitted approvals resolve to YOLO despite safer alternatives, or an omitted wrapper
  brings in a remembered command.
- **Enter:** Pause for an unseen permission increase or newly loaded wrapper. Keep direct permission choices, ordinary
  launches and first selection of a clearly labelled YOLO-only agent immediate.
- An existing YOLO question suffices for the permission change alone. Already visible launcher choices need no
  additional pause.

#### Why

An explicit default delegates the decision. An omitted field leaves it vulnerable to unrelated launches changing the
result. Goose illustrates the difference.

A wrapper can confer production access regardless of permission mode. Choosing an agent doesn't establish that I
intended to use its remembered credentials.

#### What the user would still run into

Some shortcuts require one template edit to restore immediate launching. A safer inherited mode might leave work waiting
for approval. Pausing for that too would prevent the surprise, but saving a fixed mode solves it without slowing
ordinary launches.

#### Doubts

The extra Enter for a newly loaded wrapper may irritate frequent users. Its potential consequences justify showing it
first.

#### What changed

Both members persuaded me to keep safer inherited modes immediate. I disagree about unseen wrappers on Enter.
Remembering a wrapper for the same agent says nothing about whether its credentials belong on today's host or project.

Option: other Confidence: confident Limits: small

### C, first answer

#### As the user

I click "Always allow from build-box" on a small request, unaware I just let every agent there delete sessions on all my
machines and edit templates, with no hint how to undo it. In Settings, I click explanatory text to copy a file path and
accidentally turn on folder trust or hook setup. In New, I Tab to an agent and hit Enter, starting it in YOLO mode
before the permission warning appears. Days after one YOLO or wrapped launch, my everyday template shortcut silently
starts in YOLO or that wrapper unseen—and Save as template never said unticked approvals follow my last launch.

#### Decision

Fix all five. Show fleet-wide reach (keeping sandbox grants accurate) and how to undo Always allow, with a brief
post-click notice; restrict trust and hook switches to their title and toggle so explanatory text is plain and paths are
selectable; pause Enter-to-launch when a choice raises permission risk above what was shown; state in Save as template
and the template editor that omitted approvals and wrappers follow the last launch; and open New instead of launching
unseen when a template shortcut inherits a non-default remembered permission or a wrapper.

#### Why

Consent only works when users see what they agree to, matching the Oct 14 escalation rule and Dec 24 approval rulings.
Option B leaves two silent traps: `press_after_choice` launches before the Oct 14 danger banner draws, and quick launch
inherits remembered wrappers like `aws-vault exec prod --` unseen with no host confirmation on any machine. Pausing
Enter only on unseen risk increases preserves fast ordinary Enter launches, and opening New only for inherited
non-default modes or wrappers preserves template consistency (`R-CM2KA`) and fast shortcuts for default or pinned
templates.

#### What the user would still run into

- Picking an agent with Enter that raises permissions now takes a second Enter to launch (necessary to show the change
  first).
- Relying on a remembered non-default mode or wrapper without setting it in a template makes its shortcut open New until
  you pin that choice in the template or launch once with defaults. Using agent defaults for unseen quick launches would
  avoid this, but makes templates behave differently inside New versus by shortcut and would drop a safer remembered
  mode (such as Goose's approve) back to YOLO (`small`).
- A hurried user can still click Always allow without reading it (necessary without an extra modal).

#### Doubts

Whether unseen quick launches should open New on inherited non-default modes/wrappers (Option A) or ignore remembered
permissions and wrappers altogether is a real design tradeoff; Option A stays consistent with New and protects safer
remembered overrides.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

My Goose shortcut asked before acting yesterday because that is how I last ran Goose; after one Guarded Claude session,
the same key starts Goose in YOLO unseen. Another shortcut silently runs inside yesterday's production-credentials
wrapper, or Enter on an agent in New starts YOLO or loads an unseen wrapper before I see it. Meanwhile, if I explicitly
saved a mode (including "use the default") or chose an agent like Pi that only runs in YOLO, extra pauses would only get
in my way. Clicking "Always allow" or warning text in Settings should never grant unexpected reach or flip a switch.

#### Decision

Do all five while keeping visible launcher memory intact in New. Always allow states its fleet-wide reach (keeping
sandbox grants confined) and undo switch with a brief notice; Save as template and the template editor explain omitted
choices; trust and hook switches respond only on their title and toggle so paths stay selectable.

Launches pause only for unseen added risk or an unseen wrapper:

- **Shortcuts open New** when an omitted approval mode lands in YOLO on an agent with safer modes (whether from
  remembered YOLO or Goose's YOLO default), unless the host's YOLO question will already appear; and always when an
  omitted wrapper inherits a remembered wrapper (since the YOLO question omits wrappers).
- **Enter in New selects without launching** (the next Enter launches) when picking an agent or tab raises permission
  risk above what was shown—including from a shell, a safer remembered mode, or the initial Guarded display onto
  Goose—or newly loads a non-empty remembered wrapper not yet shown.

**Launches that remain immediate** (subject only to the host's YOLO setting):

- Shortcuts where a template explicitly sets approvals—including an explicitly delegated "Agent default"—or explicitly
  sets a wrapper (including "None").
- Shortcuts for agents with no safer mode (Pi, OpenCode, custom agents) when no unseen wrapper is inherited.
- Shortcuts with omitted approvals resolving to Guarded or any safer inherited mode (such as Approve on Goose or OMP).
- Enter directly on a permission mode, ordinary non-escalating Enter picks with no unseen wrapper, and picking a
  YOLO-only agent first on a bare fresh form with no unseen wrapper.

#### Why

The minimum boundary is visible consent for added risk, separate from visible launcher memory in New. Farhelm already
distinguishes omitted permissions (`None`) from an explicit default (`Some(None)`, how `save.rs` stores an explicit pick
of the agent's default), and `offers_only_yolo()` agents cannot even hold an Approvals field in templates
(`fields.rs:230`). Reusing an existing host YOLO question for permission-only pauses avoids double-prompting on default
hosts, while pausing on newly loaded wrappers closes an unguarded credential path on both shortcuts and Tab-Enter.

#### What the user would still run into

- Bare shortcuts open New until you save an explicit mode or empty wrapper once; using agent defaults for shortcuts
  instead would break consistency with New and could drop a wanted wrapper (`small`).
- A shortcut inheriting a safer mode (like Approve on Goose or OMP) starts immediately and may pause for agent approval;
  pausing there too would interrupt safe launches (`small`).
- A bare fresh-form Enter on a YOLO-only agent still launches at once when host YOLO questions are off, and an agentless
  "Agent default" template stacked with Goose launches immediately (both avoidable with extra pauses that complicate
  explicit choices; `small`).
- Escalating Enter picks take a second Enter, and a hurried user can still click Always allow unread (necessary).

#### Doubts

Users who intentionally rely on remembered YOLO or wrappers across bare templates will hit New until they save those
fields once; whether to also pause shortcuts inheriting a more restrictive mode remains debatable.

#### What changed

Kept `Option: other`, `Confidence: unsure`, and `Limits: small`, and tightened three details: adopted Member A's rule
that an explicitly delegated "Agent default" starts immediately; adopted A and B's agreement to let an existing host
YOLO question serve as the permission pause on shortcuts (while still opening New for inherited wrappers); and adopted
Member B's pause when Enter in New newly loads an unseen remembered wrapper. I still do not pause shortcuts for safer
inherited modes (A's reasoning) and still keep shell-to-YOLO and remembered-safer-to-YOLO Enter jumps guarded even for
YOLO-only agents.

Option: other Confidence: unsure Limits: small

## Maintainer review

> This is a little bit unfair feedback to the council, but the behavior that was at play with the base settings prior to
> applying the template was fundamentally broken and ridiculous. I am not entirely sure if that was in the spec somehow
> or not, but this was a case where a judgment call should be that the problem being pointed out by this finding (or at
> least most of them) is caused by an obvious fundamental bug that some ridiculous agent somehow snuck in at some point
> in the past, rather than assuming the current behavior is reasonable.

The maintainer chose all three settings changes. New must launch with the permissions the user saw. Launching a template
by name with Command-J in Emacs must start from intrinsic defaults for settings the template omits. The maintainer
rejected carrying over the last launch and pausing to ask about those inherited settings.
