# Should Farhelm stop telling an agent to delete and recreate an older template whose name has spaces or slashes?

- Outcome: confident
- Reserved: yes, following Farhelm's own refusal advice can permanently delete a template whose original name cannot be
  restored
- Asked by: triage of trailing-following-agent-advice-deletes-legacy.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-28

## The question

Earlier versions of Farhelm allowed saved agent template names containing spaces or slashes. Today Farhelm still lets
you keep such a template and edit its fields in Templates, but forbids creating new templates with those characters.
Farhelm also does not let an agent add a start or resume command to an existing template in place; if you ask an agent
to do that, Farhelm refuses the edit and tells the agent — both in the refusal message and in the instructions Farhelm
gives agents — to delete and recreate the template instead.

When the agent follows that advice, it deletes the template (after you click Allow, or immediately without asking if
Always allow is enabled for that host, with no Undo) and then tries to create a replacement under the same name. Farhelm
refuses to create the replacement because new template names cannot contain spaces or slashes, leaving the template
permanently gone under its original name even though editing it in Templates would have kept the name intact.

The choices were:

- only advise delete-and-recreate when the template's name is valid for creating a new template, and for older templates
  with spaces or slashes tell the agent to ask the user to edit the template in Templates (updating the instructions
  Farhelm gives agents and Farhelm's written rules to match);
- change nothing.

## As the user

I have an older saved agent template whose name has a space or slash, and I ask my agent to add a start or resume
command to it. Farhelm refuses and tells the agent to delete and recreate the template. The agent follows that advice —
either automatically under Always allow or after I click Allow trusting Farhelm's own instructions — and then Farhelm
refuses to recreate the template under that name. My template and the name I rely on are gone, even though editing it in
Templates would have preserved both.

## Decision

Only tell an agent to delete and recreate an agent template when that template's name is allowed for creating a new
template. For older templates whose names contain spaces or slashes, tell the agent to ask the user to edit the template
in Templates instead, and update the instructions Farhelm gives agents and Farhelm's written rules to match.

What remains:

- For an older template with spaces or slashes in its name, the user must open Templates and add the command themselves.
  This is avoidable by letting agents add a start or resume command in place with explicit approval, and it is small
  because editing in Templates takes a moment, preserves the name and shortcuts, and affects only older templates.
- For eligible names, deleting and recreating still clears shortcuts and can fail after deletion, and an agent could
  still choose to delete and recreate on its own initiative. This is avoidable with a single-step replace action, and it
  is small because Farhelm already warns about shortcuts and asks for approval unless Always allow is on.

Letting agents add start or resume commands in place or adding a single-step replace action was turned down because it
broadens what agent template edits are allowed to do. Dropping the delete-and-recreate advice for every template was
also turned down so agents can still complete the change themselves for ordinary template names.

## Why

Farhelm should not steer an agent into a destructive deletion whose recovery step Farhelm itself will reject, especially
when `Always allow` removes the chance to notice before deletion and there is no Undo. This follows the 2026-12-26
safer-refusal-advice ruling (`product-council/decisions/2026-12-26-safer-refusal-advice.md`, `#6883`), which kept
delete-and-recreate advice only where recreation can preserve the template.

The implementation cost is tiny (~25–45 lines): gate the delete-and-recreate refusal sentence in
`crates/farhelm-helm/src/agent_requests.rs` on the existing `check_new_template_name(&name).is_ok()` helper (covering
Unicode whitespace and both `/` and `\`), and update `crates/farhelm/src/agent_instructions.rs` and the spec to match.

## Where the members differed

All three members chose Option A in the first round, so there was no debate. A noted it would also accept dropping
delete-and-recreate advice for all templates, though keeping it for valid names lets agents finish ordinary requests.
The best argument against Option A is that few or no users still have templates with legacy spaces or slashes in their
names, making even a small special case unnecessary.

## Members' answers

### A, first answer

#### As the user

I ask my agent to add a start command to my old template "GPU dev". Farhelm tells it to delete the template and make it
again. I click Allow because that sounds routine. Then the new one is refused because of the space in its name. My
template is gone, and so is the name I use. I'd blame Farhelm, because its own advice caused this.

#### Decision

Farhelm never advises deleting a template it wouldn't let anyone recreate under the same name. For those, the agent asks
me to add the command in Templates, where the name and everything else stay intact.

#### Why

The maintainer already ruled that refusals shouldn't steer anyone into losing work, and chose editing in Templates as
the safer route. This is a case that ruling missed.

The change is tiny: one extra condition, plus matching wording in the refusal, the agent's instructions and the spec.
The check for allowed new names already exists and can be reused.

A simpler choice would drop the delete-and-recreate advice for every template. I'd accept that too, but it would stop
agents from finishing this task themselves for ordinary names, where recreating works.

#### What the user would still run into

- For an old name, I make the edit myself in Templates. This is avoidable by letting agents make this kind of edit, but
  it takes a moment and affects only older templates.
- For ordinary names, recreating clears the shortcuts. Farhelm says so, and the agent can set them again.

#### Doubts

An agent might still delete and recreate on its own initiative. Unless Always allow is on, I'd see an approval card
first.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I ask my agent to add a resume command to an old template called `work review`. I still use that name regularly. I
expect the agent either to make the change or explain how I can make it myself. Following Farhelm's own advice shouldn't
leave me unable to put my template back.

#### Decision

When the original name cannot be used for a new template, tell the agent to have me edit the existing template in
Templates. Give the same advice in the agent's instructions.

#### Why

The maintainer explicitly retained delete-and-recreate advice for agent templates without hidden commands on
December 28. That decision assumed there was nothing the agent needed to preserve that it couldn't recreate. Here the
name itself is such a thing.

An agent deletion commits independently, clears shortcuts and has no Undo. Approval doesn't make the subsequent creation
possible, and Always allow can eliminate the opportunity to notice the mistake.

Reuse the existing new-name validation, including Unicode whitespace and both kinds of slash. This is a small correction
that preserves the intended exception for eligible names.

#### What the user would still run into

I have to make this particular change myself. Letting the agent switch launch kinds safely in place would remove that
step, but would broaden what agent edits can do. The inconvenience requires both an older name and a request to switch
how the template launches.

For eligible names, recreating still clears shortcuts and can fail after deletion. The existing warning matters. An
atomic replacement operation could avoid that separate risk.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

I have an older saved agent template whose name has a space or slash, like `work/claude`, which still works fine and can
still be edited in **Templates**. I ask an agent to add a start or resume command to it. Farhelm refuses and tells the
agent to delete and recreate the template. The agent follows that advice—either immediately if **Always allow** is on
for that host, or after I click Allow trusting Farhelm's own instructions—and then Farhelm refuses to recreate
`work/claude` because spaces and slashes are forbidden in new template names. My template is permanently gone under its
original name, even though editing it in **Templates** would have kept it intact.

#### Decision

Only tell an agent to delete and recreate an agent template when that template's name is valid for creating a new
template; for older templates with spaces, `/` or `\`, tell the agent to ask the user to edit it in **Templates**
instead, and update the agent's built-in instructions to match.

#### Why

Farhelm should never steer an agent into a destructive step whose recovery step Farhelm itself will reject. Because
`ApprovalAction::TemplateDelete` does not require a direct Allow when **Always allow** is enabled, an agent following
Farhelm's refusal message can wipe out a legacy-named template with zero Undo and no way—even in the UI—to restore its
original name. This is the exact same pattern already ruled on in the 2026-12-26 safer-refusal-advice decision. Gating
the delete-and-recreate sentence in `crates/farhelm-helm/src/agent_requests.rs` on
`check_new_template_name(&name).is_ok()` and updating the corresponding sentence in
`crates/farhelm/src/agent_instructions.rs` and the spec is a tiny ~25–45 line change with no downside.

#### What the user would still run into

- **Agents still cannot add commands to legacy-named templates themselves:** I have to open **Templates** to add a start
  or resume command to a template with spaces or slashes in its name. Avoidable by letting `template edit` switch launch
  kind with an explicit approval card; small, because editing in **Templates** works in place and preserves the name and
  shortcuts.

#### Doubts

None.

Option: A Confidence: confident Limits: small

## Maintainer review

The maintainer disagreed. They left the council rating pill unselected and wrote in the council feedback box: "It's just
not worth it because of the tiny number of people, possibly zero, that this is going to help. I have very few users, and
these old templates probably don't exist anywhere in the world." In triage they chose "Drop without changes", leaving
the council's recommendation unimplemented.
