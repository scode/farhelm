### What this was about

This plan fixed two small mistakes in the Trash dialog and repaired tests of the hosts and settings pages. It settles
twelve findings from code and test reviews. In triage on 2026-12-24 you decided to correct every message that is untrue,
and to fix the tests that have an obvious repair and guard real behavior. That covers eleven of them. The twelfth, the
question that stayed open, was recorded without asking you, because an existing product rule already required the fix.

The two mistakes in Trash:

- **A question that began with "Also".** When Trash held only entries that Farhelm couldn't check, "Delete all" asked
  "Also try to delete 2 unchecked entries on …", with nothing before it. It now begins "Try to delete". When a sentence
  about checked checkouts comes first, it still says "Also try to delete". Both forms now end with a question mark
  instead of a period, like the question about checked checkouts above them.
- **A question that stayed open for nothing.** You press the "Delete all" for all hosts, and before you answer, another
  window or client removes everything the question names. The question stayed open. It kept each checkout's own Delete
  unavailable, and the first attempt to close Trash only closed the question. By reading the code, confirming it also
  left a false message that the checkouts could not be deleted. It now closes by itself. A question about one host
  already did so once that host's trash was empty.

The other ten findings were tests that would have missed a mistake. The app itself behaved correctly in all ten. These
mistakes now make a test fail:

- You close Add host while Farhelm is still checking, with "Set up new hosts without asking" or "Create Tensorlake
  sandboxes without asking" on, and Farhelm installs on the machine or creates a paid sandbox anyway.
- Closing Add host also stops the check of a machine, so that a machine already running Farhelm is no longer added.
- Wrong help under "Run farhelm commands without asking".
- Wrong words or color in Hosts, or the wrong cause on session rows, for a host that waits for a sign-in, needs one or
  is managed by another Farhelm.
- An amber key that is missing from a host that waits for or needs a sign-in, or that shows on a host that doesn't.
- A switch for the folder-trust hints of Muse and Antigravity, or for Antigravity's hook reminder, that saves or shows
  another switch's choice.
- An ntfy form that can still be changed while it saves, or whose main switch still works while it sends a test.
- A Build button that works although Farhelm's SSH key can't be read.

### Things you should know

- **When the question stays open.** It closes only when Farhelm's current lists show nothing it named. A host that was
  removed from Farhelm counts as gone, although its trash may still hold the checkouts, because they can't be deleted
  from here any more. While a host it names is being read, can't be read or isn't connected, it stays. It also stays
  while something it named is still listed, even as being removed. Closing this way deletes nothing.
- **Size of that fix.** The triage entry says to stop and ask you if it goes over about 100 lines. It has 108 changed
  lines, 96 added and 12 removed, with its tests. The agent that built it read that as about 100. The agent that lands
  the plans confirmed that on your behalf on 2026-12-25, when it answered this plan's blocked question.
- **Two more tests.** Two neighboring tests of Add host looked at a dialog that was already closed, so they could not
  fail. They had the same mistake as one of the findings, and they are fixed too.
- **Switches.** Three of the eighteen switches had no test of what they save, and now have one. The plan chose not to
  fold all eighteen into one test, which the triage allowed, because the others are tested where they are used. The cost
  is that a switch added later gets no such test unless someone remembers to write it.

### Open questions and possible follow-ups

No open questions. Three possible follow-ups came out of the wording review. They are about older words in the "Delete
all" question that this plan didn't touch. They are left over because you decided on the smallest change for each
message, and because the agent that lands the plans, answering this plan's blocked question on your behalf, said to
leave them alone. No queued plan covers them.

- **The hover help of "Delete permanently" can promise too much.** It always says "Permanently delete these folders.
  Uncommitted or unpushed work in them will be lost." When Trash holds only entries that Farhelm couldn't check, that is
  not certain: Farhelm deletes only what it can verify, and the rest stays on disk. The text of the question itself says
  this correctly. The help also says "these folders" when there is only one. This is the one of the three most worth
  fixing.
- **One unchecked entry is called "these".** The question about a single unchecked entry goes on with "Farhelm will
  delete any of these it can verify", and "in them".
- **One checked checkout is called "them".** The question about a single trashed checkout goes on with "Work in them
  that was never committed or pushed is lost permanently".

The rule reviews also suggested one more test reference for each of three rules. The amber key's rule now has it, in
#6510, although the plan doesn't list that one. The other two are left over: the rule about the "Manage sessions on this
host without asking" switch (R-4WE27) and the one about the sessions of an unreachable host (R-MYHGM). They are in rule
files that this plan doesn't otherwise change, and touching those calls for another rule review. The tests exist and run
either way.

### The PRs

- [#6507](https://github.com/scode/farhelm/pull/6507/changes): the question no longer begins with "Also", and it ends
  with a question mark.
- [#6508](https://github.com/scode/farhelm/pull/6508/changes): the question closes once everything it names is gone.
- [#6509](https://github.com/scode/farhelm/pull/6509/changes): tests of closing Add host and of the permission help.
- [#6510](https://github.com/scode/farhelm/pull/6510/changes): tests of hosts that wait for a sign-in, need one or are
  managed by another Farhelm.
- [#6511](https://github.com/scode/farhelm/pull/6511/changes): tests of the switches, the ntfy form and the unreadable
  SSH key.

### Checks

- The stack now sits on main at `8b8b4e40`. Main has changed since, also in the sign-in code and in test files that
  these PRs edit. The landing takes that in.
- Run after that move: the 1750 desktop app tests of Trash, hosts, the session list, settings and sign-in, with
  `cargo nextest run -p farhelm-gui`, all passed, run `f81d2a06-4028-49bf-997a-37d94356b3a6`. These include the tests
  that quote the changed question. Only one rule's list of tests changed after it.
- Run after that move: `cargo clippy -p farhelm-gui --all-targets`, clean, and a type check of each PR on its own with
  its tests. The checks of formatting, test delays, rules and changelog drafts are clean too.
- Reused, from before that move: the 18 new or changed tests with the code they guard broken on purpose, in several
  sets. Each test failed at least once, as it should. Runs `d8c66af0-34dc-464d-859e-9bab81c82c38`,
  `5ecd4ddc-1a7c-4e00-bc22-a80fb548a576`, `bdfbab9a-d1cf-42f3-be3d-daf2fda12d18`, `ab21365f-4f6c-479d-a55e-96dd614271d6`
  and `d4b02696-4b5d-4ffc-9d16-287fb82a9de4`. One more set, `18c9b8ef-b592-42bf-bf56-88d491623bfb`, broke the wrong code
  and doesn't count. The agent that built the stack made these runs while it was working on it, on main at `7e724eb1`,
  and its log doesn't name the exact revision of each. They still apply: main changed neither those tests nor the code
  they guard up to `8b8b4e40`. The question marks came later and changed one of the 18 tests, but only in the words it
  expects.
- One earlier run of the affected tests had two failures. They were the two neighboring tests above, once their helper
  no longer accepted a closed dialog. Both pass since the fix.
- Skipped: the rest of the test suites, because nothing outside the desktop app changed. The app was not started by
  hand, because tests that draw the real dialog cover both Trash changes. No reference pictures were compared, because
  none shows a question about unchecked entries.

### Reviews

- Code review of each PR: eleven small findings in four PRs, all taken. None was a mistake in how the app behaves.
- Review against the product's rules, of the three PRs that touch a rule file and of the whole stack: one untrue
  sentence in a test's description, corrected without another review because only text changed. No rule's text changed.
  Four rules now name more tests that check them. The review ran before the stack moved onto main at `8b8b4e40`, before
  the question marks and before the added reference for the amber key. It was not repeated. Up to that commit, main had
  changed nothing in Trash, hosts, settings, the session list or sign-in: it had gained changes to the session launcher,
  templates, quick launches and how a failed launch is reported. The question marks change no rule, and the added
  reference names an existing test.
- Wording review: run by the agent that lands the plans, because the reviewer's tool was signed out where this plan was
  built. It covered the whole stack and made four findings. The one about the sentence this plan changes was taken: it
  is the question mark above. The other three are the possible follow-ups above.
