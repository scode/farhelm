# Can review findings that are wrong, or were already decided, be dropped?

- Outcome: tentative
- Reserved: no
- Asked by: triage of 39 findings that are mistaken or were already decided, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Code reviews of Farhelm produced 39 findings that lead nowhere new. Seven are mistaken: the problem they describe
doesn't happen. The others report again what the maintainer discarded before, 17 of them about when Farhelm warns that a
link's text doesn't match its address. For example:

- Link text with an invisible letter in a site's name gets no warning. Hovering still shows the real address.
- An honest link labelled “user.id” does get a warning, because .id is also a country's ending.
- A stray hyphen after a package name in a sandbox recipe removes that package.
- Mistaken: a hostile host could write fake lines into Farhelm's log, through the code that says which Farhelm manages
  it. That code can only be four letters or digits, so it can't happen.

The needless warning on names from code, such as “user.id”, comes up now and then. The rest are rare, very rare, or
don't happen.

The choices were to drop them all but fix two needless warnings on honest links, the one on “user.id” and one on a colon
after a site's name (A), to drop them all and add a sentence to the rule on link warnings (B), or to drop them all and
change nothing (C).

## As the user

I want a warning when a link is obviously fake, and hovering over a link always shows me where it goes. An unneeded
warning on an honest link is only mildly annoying. I'd be more upset if Restart disappeared from a session whose
conversation still exists, but that takes a disk error at the moment I press it.

## Decision

The recommendation is to drop all 39, and to add a sentence to the rule on link warnings: they catch common disguises,
will sometimes miss one or warn about an honest link, and the address shown on hover is what counts.

What you would still run into:

- Now and then an unneeded warning on an honest link, for example one labelled “user.id”. This is avoidable for the two
  kinds in A, for about 30 lines of code, and small, because it costs one more confirmation.
- Rarely, a disguised link without a warning. This is necessary in part, because no list of look-alikes is complete.
- A package name typed with a hyphen at the end is removed from the sandbox, not installed. This is avoidable for about
  12 lines and small, because it takes a typing mistake.
- After a disk error, a session of the agents Pi or OMP can lose its Restart button. You can still reopen the
  conversation by naming it. This is avoidable for about 45 lines and rare.

## Why

The maintainer had already settled these, and was tired of new reports about links. Without the sentence, the next
review would find another way to disguise a link. The seven mistaken findings describe problems that don't happen.

## Where the members differed

All three wanted the sentence and first agreed on dropping almost everything; one would have fixed three others. In the
debate that member gave up two of them but kept the one about Pi and OMP, because it fits with other work on Restart.
The other two would drop it, because the same defect was dropped before. One member added that the sentence should cover
unneeded warnings too, and the option was reworded that way after the council had answered.

## Members' answers

### A, first answer

#### As the user

I hover over a link and see where it really goes. Now and then an honest link labelled `user.id` asks me to confirm,
which is mildly annoying. I wouldn't notice the other link cases. A mistyped package name breaks only a sandbox image
that I can rebuild.

#### Decision

Drop them all. Add one sentence to the rule on link warnings: it catches common disguises, it will sometimes miss one or
warn about an honest link, and the address shown on hover is what counts.

#### Why

Seven of these describe problems that don't happen. For the others I checked, the records match: both package-name
findings and the lost Restart offer for Pi and OMP were already turned down, for reasons that still hold.

On link warnings, the maintainer said the solution was settled and that they didn't want more nitpicks. Seventeen more
arrived anyway. Without the sentence, reviews will keep producing them, so B is better than C. The sentence should cover
false alarms as well as missed disguises, because both kinds keep coming back.

A costs only about 30 lines, but it reopens a list with no natural end. After `.id` come `.is`, `.it` and `.to`.

#### What the user would still run into

- An occasional warning on an honest link. Avoidable, for about 30 lines for the two easiest kinds. One extra
  confirmation, and nobody has shown that real programs often use such labels.
- A rare disguise that gets no warning. Partly necessary, since no list of look-alikes is ever complete. Hovering still
  shows the address.
- After a disk error, a Pi or OMP session can lose its Restart button although the conversation is intact. Avoidable
  with a small fix. Rare, and you can still restart by naming the conversation.

#### Doubts

If agents start labelling many links with code names, the false warnings would deserve a fix. I didn't recheck all seven
mistaken findings myself.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

I'd be mildly annoyed by an unneeded warning on an honest link, and I can always see where it goes. I'd be more upset if
Restart disappeared from a session whose conversation is still there, but that takes a disk error at the moment I press
it.

#### Decision

Drop all 39, including the three B would fix. Add the sentence to the link rule: it catches common disguises, it will
sometimes miss one or warn about an honest link, and the address shown on hover is what counts.

#### Why

Each of B's three already has a ruling on the same or a nearly identical problem, and nothing new has come up since:

- **Pi and OMP losing Restart:** this exact defect was dropped under the maintainer's rule on agents other than Claude
  Code and Codex. The conversation survives, and you can still reopen it by naming it.
- **Uninstall and an unmatched service:** the same gap on Macs was discarded. It takes a manual change on the host.
- **Old Codex hook settings:** the maintainer knew of no users it affects.

#### What the user would still run into

- An occasional needless link warning. Avoidable for the two easiest kinds, for about 30 lines. It costs one extra
  confirmation.
- A rare disguise without a warning. Partly necessary, because no list of look-alikes is complete.
- Restart lost on a Pi or OMP session after a disk error. Avoidable, for about 45 lines. Rare, and there is a way back.

#### Doubts

The Pi and OMP case is the closest call. If the maintainer decides elsewhere in this triage to fix other Restart bugs in
those agents, this one belongs in that work.

#### What changed

My decision didn't change. B is right that the Pi and OMP repair is cheap and that Codex and Grok already behave better,
but the maintainer has turned down this exact defect. The three weak tests don't affect users.

Option: B Confidence: confident Limits: small

### B, first answer

#### As the user

I sometimes see a link labelled with a piece of code, like `user.id`. I’d be mildly annoyed by an unnecessary warning,
but I’d still want to see where it goes. I’d care considerably more if one temporary file error permanently removed
Restart from a session whose conversation was still there.

#### Decision

Adopt B’s rule for link warnings and close the mistaken and previously settled reports. Keep three repairs outside that
dismissal. Preserve Restart for Pi and OMP after temporary read failures, refuse uninstall when the loaded service
cannot be matched to the intended one, and respect existing Codex hook settings written as a single table.

#### Why

A bare `user.id` could genuinely name a website. Ignoring `.id` trades a false alarm for a missed warning. The existing
comparison is deliberately approximate, and showing the real destination remains essential. Close further variations
unless they demonstrate a materially different failure.

The owner-name report overlooks validation when the connection opens. I also found the earlier decisions about package
names and template labels.

The three exceptions have concrete, inexpensive remedies. Pi and OMP currently discard the saved file location even on a
temporary read error, unlike Codex and Grok. Uninstall skips a comparison when the loaded service path cannot be
resolved. The legacy Codex check recognizes dotted hook settings but misses the table spelling.

#### What the user would still run into

Unusual link labels can still warn incorrectly or escape warning. More recognition rules could reduce particular errors.
Recipe typos can affect a fresh build, shortcut-filled forms can lack their source, and unusual drag, menu, nested-agent
and custom-launch cases remain. Removing those requires separate validation, state tracking or compatibility work.

#### Doubts

I couldn’t substantiate an earlier decision covering every non-link finding. In particular, a nested agent obscuring a
conversation switch deserves separate attention if it loses the intended Restart target.

Option: other Confidence: unsure Limits: avoidable

### B, final answer

#### As the user

If I restart a Pi or OMP conversation while its storage is temporarily unavailable, I expect to try again when the
storage returns. Discovering that I have to find the conversation’s identifier myself would be aggravating, especially
when I’ve already closed the agent.

An occasional inaccurate warning on a link is less concerning because I can inspect its actual destination.

#### Decision

Keep `pi-omp-restart-lost-on-read-failure` for repair alongside the other Restart work. Drop the other 38 findings and
document that link warnings catch common disguises, can miss some or warn unnecessarily, and need no further review for
variations of those known limitations.

#### Why

A temporary inability to read a conversation offers no evidence that the conversation disappeared. Farhelm already
distinguishes those outcomes for other agents. Reusing that distinction avoids permanently removing a valid Restart
offer.

This is particularly worthwhile if the other Restart repairs go ahead. It establishes one understandable recovery
behavior across agents.

I agree with closing the link findings. A bare code identifier and a real domain can have identical spelling. Adjusting
the list of endings repeatedly moves the false alarms around. The three weak tests establish no present product
malfunction.

#### What the user would still run into

Unusual link labels can still mislead the warning. Occasional honest links will warn. Recipe typos can change a fresh
build, shortcut-filled forms can omit their source, and unusual older launches, host configurations or nested agents
retain their existing limitations. Additional recognition, validation and compatibility handling could reduce these
effects.

#### Doubts

The Pi and OMP repair revisits an explicit decision to tolerate gaps in those integrations. The conversation itself
survives, and a knowledgeable user can reopen it by name.

#### What changed

The earlier rulings and actual prerequisites persuaded me to drop the uninstall and legacy Codex repairs. I retain the
Pi and OMP fix because the related Restart work changes its marginal cost, and losing an otherwise valid recovery option
is a substantially worse experience than the other accepted differences.

Option: other Confidence: unsure Limits: small

### C, first answer

#### As the user

I care that Farhelm warns me about obvious fake links while always showing the real destination on hover. I don't want
Farhelm constantly churning over exotic Unicode disguises or arguing about whether `user.id` looks like an Indonesian
website. And I certainly don't want engineering time spent on bugs that don't actually exist or already-settled debates.

#### Decision

Drop all 39 findings, and add one sentence to Farhelm's link-warning rule stating that it catches common disguises only
(while hover always shows the real destination) and that reports of further disguise or false-alarm edge cases aren't
wanted.

#### Why

Seven of the 39 are mistaken, three are test-only gaps where shipped behavior is already right, and the rest repeat
settled decisions—17 of them link-text heuristics the maintainer explicitly closed on November 24 after extensive
review. Even Option A's two "easy" link tweaks carry real tradeoffs: excluding two-letter country endings like `.to`,
`.be`, or `.it` to quiet code names weakens warnings on real domains (`dev.to`, `youtu.be`), and keeping `?` as a
mismatch was intentional and test-pinned. Adding one sentence to the rule fixes the recurring pattern so future reviews
stop re-filing link-warning nitpicks, which Option C would fail to prevent.

#### What the user would still run into

Exotic Unicode tricks can bypass the link mismatch warning (though hovering always shows the true address), and
occasional honest labels like `user.id` or `github.com:` can trigger a false warning. Perfect accuracy on heuristic
link-text scanning isn't possible without endless tuning and precision/recall tradeoffs, and the remaining noise is
minor.

#### Doubts

Three of the 39 findings are genuine weak tests (`typing-contention-test-sees-only-busy`,
`malformed-snapshot-cases-refused-too-early`, `failed-connection-read-bound-test-too-weak`) rather than mistaken bug
reports, though nothing is wrong for users today.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

I want warnings for obvious fake links while hovering always shows the true address. I don't want endless churn over
obscure Unicode tricks, occasional code-name warnings like `user.id`, bugs that don't actually happen, or debates that
were already closed.

#### Decision

Drop all 39 findings, and add one sentence to Farhelm's link-warning rule saying that it catches common disguises only,
may occasionally miss a disguise or warn on an honest link, and that the destination shown on hover is what counts.

#### Why

Seven findings are mistaken, three are test-only gaps where shipped behavior is right, and the rest repeat closed
decisions—including 17 link-warning nitpicks after the maintainer's November 24 ruling. Covering both missed disguises
and false alarms in the new sentence prevents both kinds from returning in future reviews. None of B's three exceptions
justifies reopening earlier rulings: `pi-omp-restart-lost-on-read-failure` was already dropped under the October 1 rule
for secondary agents (and the conversation file survives); `uninstall-accepts-unresolvable-unit-path` matches the
November 21 Mac discard and requires a manually altered host service path; and `legacy-codex-hooks-table-not-recognized`
was explicitly discarded on October 10 as zero-user legacy complexity.

#### What the user would still run into

Rare disguised links can omit the mismatch warning (hover still shows the true address), and occasional honest labels
like `user.id` or `github.com:` can trigger a false warning. Secondary-agent read failures can still require naming the
conversation to resume. Partly necessary for heuristic link scanning and minor overall.

#### Doubts

Three of the 39 findings are genuine weak tests rather than mistaken bug reports, though nothing is broken for users
today.

#### What changed

Held Option B (aligned with A), adding A's useful refinement that the rule sentence cover occasional false warnings as
well as missed disguises, and answered B's three exceptions using the confirmed earlier rulings.

Option: B Confidence: confident Limits: small
