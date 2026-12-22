## What this was about

You can move your Farhelm setup to another machine by exporting it and importing the file there. If the old machine had
the new one under Hosts, the file lists the new machine as a remote SSH host. The import already removed that host's
recorded identity, because the new machine is itself that installation and two hosts can't both claim it.

It kept what you had allowed that host, though: its five "without asking" permissions, its credential choices and its
outbound tunnels, which let a host reach services on your machine. With no identity recorded, Farhelm accepts whichever
machine first answers at that address. If you changed the address, or another machine answered there, that machine would
have received permissions, credentials and tunnels meant for a different one. A code review found this by reading the
code, not from a report of it happening.

At triage you chose to fix all of it: clear the permissions, the credential choices and the tunnels together with the
identity, and make the import question count only what will be imported. Both are done.

## Things you should know

- **What changes for users.** An imported SSH host that is the machine you're importing on still arrives, but without
  permissions, credential choices or tunnels. Every other imported SSH host keeps them as before.
- **The import question** no longer counts tunnels on such a host. (The line shown after an import never mentioned
  tunnels, so it reads the same.)
- **Earlier imports are not repaired.** A host that an older version already imported this way keeps the permissions,
  credential choices and tunnels it arrived with. Clearing those settings on the host, or removing the host, fixes that.
  The plan covered only new imports.
- **A machine that has no identity recorded yet matches nothing.** An imported host then keeps its identity and its
  settings, as before. That doesn't reopen the problem: the kept identity still ties the settings to one installation,
  so a different machine at that address doesn't get them.
- Four product rules were updated, as the plan asked: what an import keeps (R-YQD2C), what the import question says
  (R-D49ES), how the tunnels are counted (R-1Z8ZE), and how moving a configuration works (R-CC2S1). The question and
  counting rules use shorter wording than the plan proposed, because their files are at their size limits. Both reviews
  compared them with the plan's text and found the same meaning.
- The change has a changelog entry as a fix, because it changes what an import keeps. The plan had expected no release
  note. The entry says so, for whoever puts the release notes together.

## Open questions and possible follow-ups

- **One sentence in the import question can be slightly wrong.** If the only tunnels in the file belong to the host that
  is this machine, the question says "SSH host outbound tunnels: not included", although the file has them and the
  import drops them. The warning after it, that importing clears the tunnels you have now, is still correct. I had
  changed the words to "none to import" and then took that back out. New wording in the app needs a review by one
  specific model through Antigravity, and Antigravity is signed out on the machine this ran on. The plan didn't ask for
  new wording, so I didn't hold up the fix for it. It is a small follow-up once Antigravity is signed in.
- **Antigravity needs signing in on that machine.** Until then, any plan run there that changes wording in the app can't
  get its required wording review and will block. An executor can't fix this, because signing in needs you.
- **The docs page on settings is now slightly wrong.** Under "Export & import" it says imported SSH hosts keep their
  outbound tunnels when that option was checked. That is no longer true for a host that is the importing machine. It is
  left over because code changes don't edit docs pages.

## The PRs

- [#5972](https://github.com/scode/farhelm/pull/5972/changes): clears the permissions, credential choices and tunnels of
  an imported SSH host that is this machine, counts only the tunnels that will be imported, updates the four rules, adds
  two tests, and removes the finding behind this plan from the review queue.

## Checks

Run now, on Linux:

- `cargo nextest run --locked -p farhelm-helm --lib`, filtered to the configuration export and import tests: 48 of 48
  passed (run `b63db1df-98b9-4396-9a07-9c2eee4b28d0`). Only comments changed in that code after it.
- The two new tests with part of the fix taken out on purpose. Both failed each time, as they should: with the counts
  ignoring the match (run `7fe4d1a9-72a2-4aff-a86d-6a807f80f806`), and with the import keeping the permissions,
  credential choices and tunnels (run `78934e5f-7654-4b49-9de8-13882e6d29a0`).
- One earlier run failed, with 47 of 48 passing (run `7ca61208-4ef6-45fd-b59f-62c2cc6fb145`). A new test compared stored
  credential text exactly, although an import rewrites its formatting. The test was corrected.
- `cargo clippy` for `farhelm-helm` and `farhelm-proto`, `cargo fmt --all -- --check`,
  `python -B scripts/check-test-sleeps.py`, `python3 releasing/check-changelog.py format` and
  `python3 -B scripts/spec-for check` passed.

Reused: nothing.

Skipped:

- The wider test suites, because the change is confined to importing a configuration and counting what is in it.
- The desktop app's own tests and reference pictures, because the finished change doesn't touch the app's code. I ran
  them for the wording I then took out, so they say nothing about this PR.
- Trying an import between two real machines, because the tests already export from one Farhelm store and import into
  another that has the matching identity.

## Review gate

- The code review (a fresh Opus reviewer at high effort) found no bug and four small things: the import sentence above,
  advice in the changelog entry that could have recreated the problem, an outdated comment, and two rules that didn't
  name the new tests. The advice and the comment are fixed. One of the two rules now names a test. The other, on how the
  tunnels are counted (R-1Z8ZE), doesn't, because its file has no room left. The import sentence is the follow-up above.
- The spec-compliance review of the whole change, by three fresh reviewers, asked for one correction, to a sentence in
  the rules' history. I corrected it, and took the import sentence back out, after that review. Both were checked
  locally, without another review.
- The user-facing text review was skipped, because the finished change alters no wording in the app.
