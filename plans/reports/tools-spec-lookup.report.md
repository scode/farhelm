## What this was about

Eight findings from code reviews about one of the project's own tools, the rule lookup (`scripts/spec-for`). Nothing
changes in the app. Reviewing agents use the tool in two ways: it lists which of the project's rules apply to a change,
and it checks the rules and their wiring for mistakes. In each finding it told the reviewer something wrong, or left
something out with at most a small hint. In most of them, the cost was that a change could be reviewed without a rule
that applies to it. The others gave false warnings, or let a reference to outdated rules pass.

You settled these findings on 2026-12-24 with one answer for 52 findings. The question was "How much should be spent on
faults in the maintainer's own tools?", and you chose "Fix what gives a wrong result, touches your own settings or gets
stuck, drop the rest". All eight are fixed.

**Follow-up reviews.** After a review, the author fixes what it found, and the tool lists what a second reviewer has to
read for that fix. That list had four faults:

- **A file that now needs more careful reading didn't say so.** When a fix turned a file from "scan the rule titles"
  into "read the summary", only the note at the top of the list named it. The file's own line looked like one the first
  review had covered. It is now marked "newly routed" on its line as well.
- **Some rules were missing.** When a fix gave a file a new reason to be read, the list could leave out the very rule
  that the reason was about. Some reasons also appeared twice, once marked as new and once not. The list now has every
  rule that the whole change needs from that file, and each reason once.
- **An edited module description was shown as it was before the edit.** This happened when the same fix also moved a
  file out of that module. The list now shows the current text.
- **A small note could hide that a module needed another look.** Whether a second review may wait until the final one
  depends on the tool saying that nothing new has to be read. If a fix added a changelog entry or a docs note and also
  changed a rule that the same module depends on, the tool said so wrongly, and the second review could be put off until
  the final one. That one would still have covered the edit. The tool now names the module. A fix that adds only the
  note still counts as nothing new.

**The checks.** These also had four faults:

- **A mistyped argument looked like a clean result.** If you gave the check for a change a file name instead of a
  commit, it answered with no warnings. It now stops with an error.
- **Taking rules away from a module hid the warnings about it.** If a change removes a group of rules from a module's
  description, code there may still cite those rules. The check for that change only counted these warnings. It now
  shows them.
- **Some references to the retired rule book went unnoticed.** Code must not cite the old rules, which are kept only as
  an archive. In the directories that still have an old rule file of their own, the check also let citations of the
  archived root one pass. It now reports them. There are none today.
- **Two common file names caused false warnings.** A rule about a user's `config.toml`, or about any `manifest.json`,
  was taken to mean an unrelated file in this repository. Those warnings are gone.

## Things you should know

- **On the main this was built from, the full check gives 376 warnings instead of 377, and still no errors.** Other
  plans change these numbers too. Three false warnings are gone: two about `config.toml` (R-T7RS3, R-TMZS8) and one
  about `manifest.json` (R-YDKKK). Two new ones appeared, and both are true (see the next section).
- **Any edit to a module's description now shows all its warnings of this kind, old ones too.** They are the ones about
  code that cites rules the module doesn't list. The reviewer has to tell the new ones from the old. For the module with
  the `farhelm` command (`crates/farhelm`) that was 69 warnings on the same main. The plan chose this over the
  alternative, which would have shown every warning about the module.
- **A rule about a file under `.cargo/`, in the review queue or among the test fixtures must now write the file's
  path.** With only the bare name, the check says nothing. A rule that says `.cargo/config.toml` in full is still
  checked.
- **A follow-up list can show a rule without its older reason.** If the first review already had that rule, the list
  still includes it, but may give only the reason that is new. In some of these cases the old tool did print the older
  reason. The older reasons are still listed when the whole change asks for a closer reading of the file than the fix
  alone does. The plan asked for this, and the tool's own description says so.
- **The mark "(base mapping)" in a follow-up list can be untrue for the whole change.** It says that a reason comes only
  from the module descriptions as they were before. The tool works that out for the files the fix changed. So the mark
  can stay on a reason that the rest of the change still gives. The file and its rules are listed either way, and the
  instructions for reviewers already say not to conclude from such a mark that a link between two modules is gone. The
  tool did this before, too, somewhat more often. I left it because none of the eight findings is about it, and an
  attempt to correct it made other marks wrong (see the review gate). The tool's description now says what the mark
  means.
- **Two more labels in a follow-up list can mislead.** "Newly routed" says that the file needs a new look, not that the
  reason beside it is new: an older main reason can carry it too. The tool's description says so. And in rare cases a
  reason that is gone lacks its "(base mapping)" mark: 3 entries in 300 random histories, against 13 before this plan. I
  left that because none of the eight findings is about it. The files are listed either way.
- **One part of a finding has no real case.** A deleted rule could lose its text when two lists were merged. The plan
  found no way to get there with a command, because a file with a deleted rule is always listed with its summary. The
  merged code handles it, and a direct test covers it.

## Open questions and possible follow-ups

Nothing here has to be decided now. The first item is the only open one that nothing else tracks: the three queued
findings wait for your triage, and the last two you have already dropped.

- **Five rules mention the install script, but someone who edits the script isn't given them to read.** Two of these
  warnings are new: how the script hands the locked part of an install to Farhelm itself (R-C9Q55), and which checksum
  file downloads are checked against (R-XK6S0). They didn't appear before because a test copy of the script made its
  name ambiguous. The other three were already reported. One matters in the same way: Mac app updates work only in the
  one place the script installs to (R-PVVC8). The remaining two hardly concern someone who edits the script: one only
  lists it among the setups that get best-effort support (R-HNJRC), and one names it only to say that it doesn't apply
  to it (R-Q86B5). The check for a change to the script does print all five as warnings, so a reviewer can still find
  them. I left them because the fix belongs in the module descriptions, and this plan changes none. No queued finding or
  plan covers them, so they stay as they are unless you ask for a follow-up. I would ask for one only for the first
  three.
- **Three related findings about this tool are still queued, waiting for your triage.** They were recorded at your
  request on 2026-12-24, while this plan was being written, and the plan says to leave that code as it is, so I did:
  - Listing the rules for a branch that is named like a folder still fails with an error
    (`spec-for-diff-fails-on-folder-named-branch.md`). The check command had the same problem, and there it is now
    fixed.
  - Removing a dependency from a module's description still hides the warnings it causes
    (`spec-for-hides-dropped-dependency-warning.md`). It is the same gap as the one fixed here for groups of rules, and
    the same small fix would do.
  - Asking about several parts of the product in one command answers only for the last one
    (`spec-for-keeps-only-last-part.md`).
- **Two findings about this tool stay dropped,** as you decided with the same answer. If a change makes a rule required
  reading and a later fix undoes that, the follow-up list doesn't mention it. And the check for undeclared links between
  modules can mistake test-only Rust code for shipped code, or the reverse, and so miss a warning or give a wrong one.

No TODO entry carries any of these.

## The PRs

- #6429: the four faults in the checks.
- #6430: the first three faults in follow-up lists.
- #6431: a note no longer hides a module that needs another look.

## Checks

Run now, on this machine. These are scripts that take seconds, so they ran directly and have no run ids:

- The tool's own tests (`python3 -B scripts/test-spec-for.py`): all passed on the final version, 226 on #6429, 232 on
  #6430 and 234 on #6431, each with that PR's own version.
- The new and changed tests against the tool as it was before each PR: they failed, as they should, and they cover all
  eight findings.
- The tool's check of the real repository (`python3 -B scripts/spec-for check`): 0 errors, 376 warnings.
- A script that a reviewer wrote to compare follow-up lists on random small repositories: 120 histories on the three PRs
  together, with no missing rule, no newly routed file without its mark, and no reason given twice. It counted the
  untrue "(base mapping)" marks described above. That was before the addition that was taken out again; the code is the
  same now.
- The instruction file check (`python3 -B scripts/check-agents-md.py`): 0 errors.

Skipped: every other test suite, because the PRs change only this tool, its tests and the triage records. No user-facing
text review, because no wording in the app changed.

## Review gate

- **Code review** (Opus at high effort, fresh context): one reviewer per PR, each of whom ran the tool and its tests.
  - #6429: no fault in the tool, one promised behavior that no test covered, and one test that could have passed for the
    wrong reason.
  - #6430: one fault, a reason that could still appear twice, once as dropped and once as new. Its reviewer also found a
    sentence in the tool's description that promised too much, and a test that didn't check its own starting point.
  - #6431: one case where the tool would wrongly ask for a new review, which no file in the repository can cause today,
    a part of the fix that no test covered, and a test that didn't check its starting point.
  - All of it is fixed. The correction to #6430 was reviewed once more. No code reviewer has read the other corrections,
    but the tests and the random comparison ran with them.
- **One addition made and taken out again.** The check of this report found the untrue "(base mapping)" mark described
  above. I added code to #6430 against it, and two reviewers each found that the addition mislabeled other reasons. The
  plan asks for a fresh look at the design before a second repair, and that reviewer advised taking the addition out. I
  did.
- **Spec-compliance review**: reviewed, then corrected without another review. One reviewer read the three PRs together,
  and confirmed that no rule had to change. It found one untrue sentence in the tool's description, about which reasons
  a follow-up list shows, and I took its wording. A second reviewer, who read the addition, found that wording still
  untrue in one case, and the sentence now has the second reviewer's wording. The reviewer who looked at the design
  supplied one more sentence, about "(base mapping)". The code is again the same as in the first of these reviews, and
  nobody has reviewed the final description since. No finding needed you. Both reviewers were new to the work and used
  my own model (Opus).
