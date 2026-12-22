### What this was about

Importing a configuration file in Settings replaces what Farhelm has saved, including its recipes, its SSH hosts and its
Tensorlake API key. While an import runs, recipe work is held off, and recipe work already running refuses the import.

There was a gap between the two. A recipe build, a Rebuild, or the preparation of a snapshot or image for a new session
first reads the recipe, the Tensorlake API key and SSH access, and only then counts as running. If an import started and
finished during those reads, nothing noticed. The work then went ahead with the old recipe and the old key. It could
start a sandbox billed to the Tensorlake account the user had just replaced, and record its result in an imported recipe
that happened to have the same name.

At triage you decided to fix this in the code. It is rare: the whole import has to finish while the build is still
reading. It was found in code review; nobody is known to have hit it.

### Things you should know

- **What the user sees now.** Such work is refused with the message Farhelm already showed while an import is running:
  "a configuration import is replacing this Farhelm's configuration; try again when it finishes". In this case the
  import has in fact just finished, so the user can try again at once. That uses the imported configuration, and fails
  if the import removed the recipe or the API key it needs.
- **An import that is itself refused does not turn away work that merely overlapped it.** Work is refused only if it
  tried to start while that import was still running, as before.
- **Starting a session had the same gap, and is fixed too.** The plan named builds, Rebuild and preparation. The code
  review found that starting a session in a new sandbox or container reads the recipe a little earlier, before the
  environment exists that would stop an import. It now makes the same check. This is about ten lines and uses the same
  mechanism.
- **One response code changed.** A Rebuild at a container host that is refused because of an import now answers as a
  conflict (409). It used to answer as an internal error (500). The text is the same.
- **Two written rules were extended**, although the plan expected no rule changes: the one on what an import locks and
  refuses (R-DRTZS), and the one on when a recipe build answers with a conflict (R-327ED). Without that they would have
  left out the new refusal. Neither weakens a promise, and neither needed your approval.
- **The PR adds a changelog entry**, although the plan called for no release note, because every fix needs one.

### Open questions and possible follow-ups

Both of these existed before this plan and are not part of the finding you triaged, so they were left alone.

- **An Add sandbox offer can outlive an import.** When a user adds a sandbox as a host, Farhelm shows an offer and keeps
  the recipe as it was when the offer was made, on purpose, so that a later edit does not change what the user agreed
  to. If an import happens between the offer and the confirmation, the sandbox is still built from the old recipe,
  though with the current API key, and the result can be recorded in an imported recipe of the same name. Whether the
  desktop app lets a user get there was not checked. The likely fix is to discard open offers when an import finishes.
  It was left because it changes a deliberate behavior, which is your decision. I would take it as a small follow-up.
- **Deleting a recipe has a similar short gap.** A recipe Delete that made its first check before an import finished can
  still go ahead afterwards, and delete an imported recipe of the same name. The window is as short as the one fixed
  here, and the same check would probably close it. It was left because it is a different operation, which neither the
  finding nor the plan covers. I would fix it together with the item above.

### The PRs

- #5987: recipe work and session starts that began before a configuration import are refused once it has finished.
  Draft, one PR in all.

### Checks

Run on the final code (only comments, rule text and the changelog entry changed afterwards):

- The 794 tests of the server's recipe, container, sandbox, import and host setup code, through the test recorder: all
  pass (run `9e7bb135-1066-4be1-86ea-dc73491d50a2`). Three of them skipped themselves because they need a built Farhelm
  program or SSH to the local machine. They do not cover this change.
- The four new tests, which together cover every place that now checks, are part of that run. Each lets an import finish
  at exactly the moment that used to be missed.
- Lint, formatting, the test-delay check, the changelog format check and the spec tree check: all pass.

Run earlier, to show that the first three new tests catch the problem: with the check taken out, all three failed, as
they should (run `5412a321-2b0e-4877-9b26-174d8a31312a`). With the check changed on purpose to also turn work away after
an import that was itself refused, all three failed too, as they should (run `18c9a5b5-194f-41a0-8393-5d76d3ba8965`).
The fourth test, for starting a session, was added later and was not tried against broken code.

Skipped: desktop app tests, since the app's code did not change, and builds against the real Tensorlake service, where
an import cannot be made to finish at the right moment.

### Review outcomes

- **Code review:** nothing serious; two medium and three small findings, all fixed. The most important was the gap when
  starting a session.
- **Check against the product rules:** reviewed, then verified with a second, narrower review of the corrections, then
  one more sentence corrected without another review. All corrections were to rule text and comments: the first version
  of the extended import rule claimed slightly more than the code does. The code was found to do what you decided, and
  nothing needed your decision.
- **Wording review:** skipped, because no text in the app changed.
