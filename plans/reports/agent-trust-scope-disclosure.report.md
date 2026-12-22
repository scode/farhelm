### What this was about

Settings, Agents has a folder-trust switch for Claude, Codex, Muse, Pi and Antigravity. With it on, Farhelm answers the
agent's "do you trust this folder?" question, so the repository's hooks, settings and commands can run without asking.
The help under the switch says which launches it covers, and that help was wrong:

- It said restarting a session keeps its trust choice. Restart with and Replace with use the switch as it is now. You
  could turn the switch on, use Restart with on a session you meant to leave untrusted, and that repository's hooks
  would run without a question.
- It said sandbox sessions trust their folder. That is true of a session's own sandbox, but a sandbox you created with
  Add host follows the switch.
- It no longer said that Command launches aren't covered, or that an agent whose requests are approved automatically can
  pick any folder.

The rewrite of the app's wording in [#5669](https://github.com/scode/farhelm/pull/5669/changes) introduced this. It is
in the 0.48.0 release candidates but in no stable release; 0.47.0 had it right. You decided in triage to correct the
help and to write down, as a rule, what it has to say.

On all five pages the help now has this paragraph:

"Applies to agent launches, not Command launches, on local hosts, SSH hosts, and sandboxes you created with Add host.
That includes New session, Clone, Restart with, Replace with, Replace as guarded instead, and sessions an agent asks to
start. An agent whose requests are approved automatically can choose any folder, and this switch applies there without
asking you. A session in its own sandbox or container trusts its folder automatically, even with this switch off. Plain
Restart and a Replace that reuses the saved command keep the session's saved trust choice."

What the switches do did not change.

### Things you should know

- The new rule says the help on every agent's page has to state four things (R-ZASES):
  1. The switch covers agent launches, not Command launches, on local hosts, SSH hosts and sandboxes created with Add
     host.
  2. It covers New, Clone, Restart with, Replace with, Replace as guarded instead and launches an agent requests, with a
     warning that an automatically approved agent can choose any folder.
  3. A session's own sandbox or container trusts its folder automatically.
  4. Plain Restart, and a Replace that reuses the saved command, keep the saved trust choice.

  The rule's summary is the plan's text word for word. The help can be reworded later as long as it keeps these points,
  and a test checks them on all five pages.
- Claude has one exception. Farhelm never marks your home folder or the folders above it as trusted, so Claude may still
  ask there even with the switch on. This is not new, and Claude's page already says it in the paragraph just above the
  new one, so the shared paragraph doesn't repeat it.
- The help is longer than before. The wording rules discourage listing every launch action, but the plan and the new
  rule ask for exactly that list, so it stayed. It now sits in its own paragraph, which makes it easier to find.
- Screen readers now read this text with Claude's switch too. The other four agents' switches already had it.
- There is no new changelog entry. The wrong help never reached a stable release, so the unreleased entry for the
  wording rewrite got a paragraph of context instead.

### Open questions and possible follow-ups

- Two pages of the docs website are imprecise. The Settings page says the switches apply on local and SSH hosts and
  leaves out sandboxes created with Add host. The agents overview says trust is automatic in Tensorlake sandboxes,
  without saying that this means only a session's own sandbox. Both were so before this plan. They were left because
  plans don't edit docs pages; a note for the next docs refresh points at both, so you don't have to do anything.

### PRs

- [#5946](https://github.com/scode/farhelm/pull/5946/changes): the corrected help on all five pages, the rule and its
  test. It also updates ten reference pictures, removes the review finding from the queue and archives its triage
  record.

### Checks

- Run: the 200 tests for Settings and Settings search, passing on the final wording (recorder run
  `48c396bc-7510-4650-8c23-e14af11650da`). They include the new test. The command was
  `cargo nextest run -p farhelm-gui --lib --locked`, filtered to those areas.
- Run: the new test on the old wording. It fails as it should (recorder run `4662dcb3-564d-432a-8c28-80820168de3e`).
- Run: every reference picture of the desktop app, rendered on the final wording with
  `scripts/check-gui-goldens.py --update` (recorder run `205f5d77-efdc-4e16-b637-5f3ea19fd6cf`). Only the folder-trust
  pages of the five agents differ, light and dark.
- Run, all passing: `cargo fmt --check -p farhelm-gui`,
  `cargo clippy -p farhelm-gui --all-targets --locked -- -D warnings`, `scripts/check-test-sleeps.py`,
  `releasing/check-changelog.py format`, `scripts/spec-for check`, `scripts/check-agents-md.py` and
  `scripts/todo-picker.py check`.
- One earlier test run did not compile, because Settings search still expected the help in its old form (recorder run
  `610add45-1909-49bb-a03d-9d5160b8af6a`). That was fixed before the passing run above.
- Reused: none.
- Skipped: the rest of the desktop app's tests and the helm, supervisor, browser and installer tests. The change is
  limited to the help text, its split into paragraphs, and what screen readers read with Claude's switch. The Settings
  tests above cover all three.

### Review gate

- Code review (opus, high): two findings, both fixed. The reference pictures still had to be updated, and a draft of the
  help said Farhelm "will trust" any folder an agent picks, which is not so for Claude in your home folder.
- Spec-compliance review: clean in both of its parts. Afterwards I made a few small corrections without another review.
  The rule's detail had said that the switch doesn't cover Command launches, "whose words Farhelm leaves as written".
  The second half isn't quite true, because Farhelm fills in Codex trust placeholders in a command, so it was removed.
  The rule still says that Command launches aren't covered. The others were splitting the help into paragraphs, adding
  the docs note, and the wording fixes below. None of them changes what the rule requires.
- User-facing text review (Gemini 4 Neon, high): one finding with two small fixes, both applied. The help says "New
  session", as the button does, and two commas were removed from the last sentence.
