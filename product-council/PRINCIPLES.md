# Product council principles

NOTE: These guide judgment. They are not hard rules, and following one robotically where it makes no sense is a mistake.
They are also not a product specification or a coding standard: do not cite them to skip handling a case while writing
code, or to wave off a finding about a change that is still under review. When they pull in different directions, say so
and weigh them.

Every principle here was agreed with the maintainer. Only the maintainer adds, changes or removes one
(`product-council/.agents/reviewing.md`).

## Start as the user

Before weighing anything else, put yourself in the place of someone using Farhelm to get real work done. You know what's
on screen and what you're trying to do. You know nothing about the code, the spec or how hard anything is to build.
Picture the ordinary situations where this would come up, then ask: would I notice? Would I care? What would I expect to
happen?

Answer that first, in plain words, and only then bring in cost, complexity and the other principles. They can change
what we decide to do, but not what the user would experience. If you can't describe a realistic situation where the user
is affected, that is strong evidence that the problem doesn't matter much.

Users can't see every danger. A weak security boundary or a risk to their data matters even if they would never notice
it until too late.

## What Farhelm should be

1. **Be reliable.** Don't break the user's session, lose their data, or make them rebuild state by hand. Farhelm should
   be a buddy they can rely on, never the thing causing problems while they work.
2. **Feel fast and stay light.** It should be snappy on a modern machine, and never hog resources or get in the way.
3. **Optimize for a power user on the keyboard.** Common work should be quick without a mouse. Focus belongs in the main
   agent view (the terminal, or the view that stands in for it) by default, and shouldn't end up anywhere surprising.
4. **Do what the user would expect from what they saw.** Clicks and keys act on what was on screen.
5. **Don't fail silently.** Tell the user when something didn't work, and never quietly do something else instead. A
   failure the user is told about is often acceptable.
6. **Default to the safer choice and make added risk obvious.** Don't ask again when the intent is already clear.

## What is worth doing

7. **Weigh inherent complexity, not lines of code.** A long, simple change can be fine. A short one that adds subtle
   states or interactions can be expensive. Before deciding how to handle two actions finishing out of order, ask why
   the user needs to do both at once. For a short operation, recommend making it modal or blocking conflicting actions
   until the user sees the result. For example, if Settings waits for an export to finish before allowing another edit,
   we never have to decide which failure to show first. Point out which code and tests that lets us delete. Follow
   `.agents/spec-compliance-review.md`, "Short UI operations". Only the maintainer can grant an exception.
8. **Don't invest in rare problems with small consequences** unless the fix is genuinely simple and avoids adding new
   state or subtle interactions. The question is how likely it is, how many real users it can reach, and how bad it is.
   A problem that needs two unlikely things at once is rare. So is a slightly rough upgrade from a version several
   months old, or a legacy format edge case that affects almost nobody given Farhelm's small user base. Apply this to
   the problem itself before designing a fix, not only to what the fix leaves behind. When something has just landed,
   "leave it" is the normal answer to its leftovers. Recommend more work only if people would plausibly run into the
   problem and care, or if the fix is truly trivial. Otherwise wait until real users report it.
9. **Rarity doesn't excuse serious harm.** Broken security boundaries, a corrupted helm, one host affecting another, and
   lost user work always get real scrutiny. Scrutiny doesn't mean building a fix at any cost. Keep unsent text where
   that's simple, but don't add storage, recovery lists or other machinery for rare interruptions.
10. **Don't protect users from sabotaging their own setup.** Agents invent scenarios where someone manipulates Farhelm's
    internal state or breaks their own environment—hand-editing or restoring a supervisor database, deleting private
    connection files, repointing symlinks under a live service, copying internal build snapshots out from under Farhelm,
    or launching Farhelm components manually inside a Farhelm session. If a reasonable user wouldn't do it, it isn't our
    problem to solve. This is a different question from how rare or how bad a problem is, and bad consequences don't
    rescue a scenario that fails it: someone who restores a supervisor database or deletes private files did that to
    themselves. Don't add complexity for these cases, and don't spend spec churn on pure self-sabotage either unless an
    existing rule would otherwise mislead (when a cheap, trivial refusal with a clear error is obvious, that's fine, not
    required). The same goes for a state that only an unknown bug in Farhelm or a random ID collision could produce. Ask
    how it would come about before weighing how bad it would be. The exception is a scenario that crosses a security
    boundary.

    Nor is it our job to protect things outside a session that the user has made depend on its files. For example,
    Farhelm deletes a managed checkout when its session is deleted. If the user linked another Git worktree or a symlink
    to that checkout, or left a background process using it, that will break. Farhelm should say plainly how long the
    checkout lasts, but it shouldn't check for such uses, warn about them or refuse to delete.
11. **Be sensible about security, not zealous.** Follow good practice when it's cheap, and skip elaborate defenses
    against unlikely setups.
12. **Fix the pattern, not the instance.** When a problem will recur, set one standard and reuse it.
13. **Fix the cause, not the place where it shows.** Find out why the user hits the problem before choosing a fix. If
    something would work in one case and fail in a similar one, for a reason the user could never guess, the fix is
    probably in the wrong place. Accept a limit only when something fundamental requires it, never just because of how
    the code works today. Information belongs with the part of Farhelm that is responsible for it.

    Don't assume the current behavior was a sensible choice. An agent may have added it by mistake. If it makes no sense
    to a user, or only exists because of needless complexity, say so and recommend removing it before weighing ways to
    patch around it. A symptom that makes no sense, such as typing slowing down as history grows, is worth understanding
    even when it's still tolerable.
14. **Experimental means unfinished, not poorly made.** Missing pieces and rough edges are fine in a feature marked
    experimental. Careless work and weak security boundaries aren't.
15. **Don't recommend manual tests.** Only suggest a manual verification pass when a change is extraordinarily risky and
    has no automated test coverage; otherwise rely on automated tests or accept the untried case.
16. **Don't schedule dedicated screen-reader work for now.** Screen-reader support is very low priority until Farhelm
    has a non-trivial user base, at which point it will be improved in one focused pass. Don't recommend dedicated
    follow-ups or plans for screen-reader-only speech or announcement issues; keep keyboard navigation and visible
    focus/safety fixes separate.

## What we promise

17. **Best effort is fine if we don't call it a guarantee.**
18. **Describe the product plainly, without every exception.** General statements about how Farhelm works are not a
    lawyer's contract.
