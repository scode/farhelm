### What this was about

Farhelm keeps one Tensorlake API key. After you saved a key of another Tensorlake project, Farhelm read every "not
found" as proof that a sandbox, a recipe's unfinished build or a snapshot was deleted. It then forgot things that went
on running and costing money. On 2026-12-24 you decided that Farhelm must remember which key each of them belongs to,
ask before it saves a key that can't see some of them, and let you forget an entry only after a warning.

The plan also fixes eleven smaller Tensorlake findings from the same triage. One failed status check ended a paid
snapshot build, a sandbox start or a Resume. Some failed setups and deletions gave advice that could not work. A
snapshot could be left behind while its build machine shut down.

### Things you should know

**Replacing the key**

- When you save a different key, Farhelm first asks Tensorlake about everything it has recorded there. If the new key
  isn't confirmed to see all of it, a question names what is in doubt, and nothing is saved until you answer. An outage
  leads to the question too, because Farhelm then doesn't know. The check can take up to 20 seconds.
- The question comes in Settings → Tensorlake, in Settings → Credentials, and when closing Settings saves the key. A
  configuration import has to wait until it is answered.
- Another key of the same project normally needs no question. Two cases still lead to one, because only the old key can
  tell: something was already deleted outside Farhelm, or Farhelm asked Tensorlake for a sandbox and never learned the
  result.

**Deleting what no saved key can confirm**

- **Delete sandbox** in Hosts, or the recipe's Delete, first fails with the reason. It then offers to forget the entry,
  after a warning that it may still exist and cost money. As you decided, the offer also comes with no key saved, or
  with one that Tensorlake rejects. It never comes from an outage.
- Forgetting deletes nothing at Tensorlake. A sandbox that still exists also keeps the agent and GitHub credentials
  Farhelm gave it. Two rules said that only for containers dropped by **Forget this host**, and now say it for sandboxes
  too (R-42X20, R-S8F1D).
- **Sandboxes from before the update:** Farhelm doesn't know their key until a saved key reaches them. One that you had
  already deleted outside Farhelm can therefore need the extra question once.
- If you cancel the question about a recipe, a snapshot that was not deleted stays in use. The code review found that
  the first version would have thrown it away. A snapshot the saved key could see is already gone by then; see the
  second open question.

**Building a recipe after the key changed**

- A build machine left over under the old key no longer blocks the recipe. Farhelm builds beside it and tries to delete
  it again at every build. As you accepted, it may cost money beside the new one until its own key is saved again.

**Builds, starts and Resume**

- A dropped connection, a server error or a rate limit no longer ends a snapshot build that is under way, a sandbox
  start, a Suspend or a Resume. Farhelm keeps checking until the time limit each of them already had, then reports the
  last error. One failed check can still end a build at its very start, while Farhelm clears leftovers and checks that
  the build name is free. No new build machine exists then, so nothing paid is lost. The plan kept it that way.
- Resume on a sandbox that is still suspending is refused at once, and says to try again once the suspension finishes.
- Setup uses a snapshot that another build finished in the meantime, and doesn't pay for a second one.
- "Run setup again" now appears only where it can help. If the sandbox is gone, the message says to delete the host.
- **A build can now fail where it used to wait.** Before a recipe builds, Farhelm shuts down a leftover build machine
  and waits for that, so that a snapshot written at the last moment is deleted too. If the shutdown takes more than 30
  seconds, the build fails and has to be started again. Another launch of the same recipe can wait up to 30 seconds
  longer.

**Containers**

- Sandboxes and containers share the message for a launch that failed and whose new machine could not be cleaned up. It
  now names the container and **Delete container** where it used to speak of an "environment".

### Open questions and possible follow-ups

- **Is it acceptable that a forgotten sandbox keeps its credentials, and should the question say so?** If the sandbox
  still exists, it keeps the agent and GitHub credentials Farhelm gave it. You accepted that for containers dropped by
  **Forget this host**, but were never asked about sandboxes. Three rules now say it, or name the forgotten sandbox as
  an exception to "removing a sandbox host deletes the sandbox" (R-42X20, R-S8F1D, R-NJ35R). The options:
  - Accept it and leave the question as it is. It warns about cost only.
  - Accept it and add one sentence to the sandbox question: revoke the credentials if someone else may have the sandbox.
    **Forget this host** already says that. The cost is a longer question. I recommend this.
  - Also try to remove the credentials before forgetting. Farhelm connects to a sandbox over SSH, without the Tensorlake
    key, so this could work while the sandbox still answers. It can't be guaranteed, so the warning would still be
    needed, and it is new work.

  The recipe question doesn't need the sentence, because a recipe's build machines get no credentials. I left this
  because you approved what these questions warn about, and credentials are not in it.
- **Should the question about a recipe say that part of it is already deleted?** The recipe's Delete first deletes what
  the saved key can see, and asks only about the rest. If that included the current snapshot, the recipe needs a new
  build even after Cancel. That happens when you rebuilt the recipe under a new key and only an old build machine is in
  doubt. I recommend adding one sentence to the recipe question that says so. If you also want the credentials sentence
  in the sandbox question, one follow-up can do both, with one wording review. I left it because it came up only in the
  last check of this report, and new wording needs another wording review.
- **What Tensorlake answers for another project's sandbox was not tested.** That needs a second Tensorlake project. The
  fix doesn't depend on it: neither "not found" nor a refusal ends a record under another key. I recommend leaving it
  untested.
- **One wrong piece of advice is left, in a rare case.** If a recipe is rebuilt with a larger disk at the very moment a
  host is being set up, the failure can still say to increase the recipe's disk size, which doesn't help. Running setup
  again gives the right advice. I left it because it needs that exact overlap and corrects itself. I recommend leaving
  it as it is.

### The PRs

- #6351: a snapshot build survives a failed status check.
- #6352: so do a sandbox start, a Suspend and a Resume, and their messages no longer name a host that isn't there.
- #6353: Resume on a suspending sandbox is refused at once.
- #6354: the helm's log says which storage error broke a recipe's rebuild or cleanup.
- #6355: setup uses a snapshot that was finished meanwhile, and the advice for a snapshot too large for the host works.
- #6356: "run setup again" only where it helps.
- #6357: snapshots written while a build machine shuts down are deleted too.
- #6432: Farhelm remembers which key reaches what.

### Checks

The slow checks ran on a rented Linux machine, against a fake Tensorlake with two accounts. The stack was rebased onto a
newer main when work resumed. All of these ran after that, except the deliberate breaks, which say so.

- All unit tests of the helm, the app and the messages between them: 8747 passed, 22 skipped; run
  `6fab90c9-4064-44fb-a642-f13d0aa6ab68`. Three tests in it did nothing, because they need a built Farhelm. They were
  run on their own afterwards and pass: setting up and updating a host over SSH, and stopping a running terminal at
  uninstall (run `4ad678c0-4c2e-489f-9d7f-dfe76d8b41a5`), and setting up the same machine (run
  `348f61d9-54ec-4ed8-8af5-435d9ec790d5`).
- After the last wording fixes, each PR was built and tested alone, from the last one down to the first, on the tests
  for Tensorlake, setup, environments and the helm's interface, and for the last PR also the app's settings tests. All
  pass:
  - #6432: 1798 passed; run `10de584b-7f98-4af5-9b03-c22bb4d84e76`. Since then one comment changed.
  - #6357: 961 passed; run `6395b7f6-d803-4264-b6df-c0657ad6bd35`.
  - #6356: 958 passed; run `e814a304-c0fa-4406-884e-f62a7badf6f0`.
  - #6355: 957 passed; run `5ac76256-aca5-4b94-8178-881893317904`.
  - #6354: 955 passed; run `a3f60005-3f35-4e0e-88b1-ea318b54f2de`.
  - #6353: 953 passed; run `e4a6307f-e587-4c4e-ae00-cc7c0705375a`.
  - #6352: 952 passed; run `4cd6a49f-b676-4a3d-ba51-ee6f45c8cb95`.
  - #6351: 946 passed; run `1ca2469e-3439-450d-b801-a5cb1e7ac592`.
- Earlier runs of this kind failed in the middle PRs: two lines of one test had ended up in another, and one test still
  expected the old wording. The last PR hid both, so the whole stack had passed. Both are fixed.
- The app's reference pictures of hosts, settings, dialogs and questions (`check-gui-goldens.py`, on the development
  machine): all match; run `d816c0f6-945b-4d79-9a61-13e7ab19573c`. There is no picture of the new questions themselves.
- That the new tests notice a break: before the rebase I broke the key handling in twelve places, one at a time, and at
  least one test failed each time. Not repeated, because the rebase left the decisions about keys as they were.
- Clippy, tests included: clean, for the whole stack and for each PR. The changelog format check and the test sleep
  check: clean. `spec-for check`: 0 errors.

Skipped, with the reason:

- A real Tensorlake account: it costs money, and the case that matters needs a second project.
- The end-to-end tests: none of them uses Tensorlake. The one for container hosts needs a real container engine, and
  only the order of a recipe's cleanup and one message changed there, which unit tests cover.
- The Mac and the installer: nothing in the change is specific to them.

### Reviews

- **Code review** (Opus, high effort), once per PR. Everything it found is fixed. For the last PR, the most important
  findings were the lost snapshots after Cancel, named above, and that a recipe could stay because of a container host
  while its Tensorlake entries were already forgotten.
- A second code review covered the rebase, where this plan meets the one that added **Forget this host**, and the new
  messages. It found four small things in messages and comments, all fixed.
- **Spec-compliance review**: complete for the whole stack before the rebase, then as a review of the changes after it.
  It asked for four rule texts to name a forgotten sandbox as an exception or to go back to the approved words (R-NJ35R,
  R-42X20, R-S8F1D, R-SQ5AE), and for the container message above. All are fixed. A last review of those fixes, at
  `e316ae74892e0aad6361519135ba449b538e3e40`, found one comment that didn't list the new message. That is fixed in #6352
  and needed no further review.
- **Rule texts.** The rules you approved word for word are in place. In ten of them, words that other plans had added
  since your approval stay (R-Z8CBT, R-K6QAM, R-RHMWC, R-NR1D5, R-PEHDG, R-HMJBJ, R-SQ5AE, R-4PAGG, R-YNKQ8, R-GYPW2);
  none changes what you decided. Six more rules changed that were not on the list you approved. The first open question
  asks you about three of them (R-NJ35R, R-42X20, R-S8F1D). The other three only describe details that follow from what
  you approved: a recipe's Delete cleans up containers before Tensorlake, and forgets nothing if the containers' cleanup
  didn't finish (R-KHSX4); a host that never asked Tensorlake for a sandbox gets no offer to forget (R-7X291); and the
  build steps name the 30-second wait for a leftover machine (R-B0VDK).
- **User-facing text review** (Gemini 4 Neon, high), twice. The plan was blocked once, because the machine it ran on was
  signed out of the reviewer. The landing monitor answered for you: it ran the first review on its own machine and sent
  the 19 findings back. All were taken, two of them as the monitor reworded them: which key to save when the saved one
  can't see a sandbox, and that **Delete sandbox** is in Hosts. The second one covered what changed after that and had
  nine. Five and half of a sixth were taken, among them the container message. The rest asked the deletion questions to
  say "the key it was created with, or another key that can see it" instead of "a key that can see it", which the
  monitor's answer had already settled, or to change lines the first review had accepted.
