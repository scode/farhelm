### What this was about

The quick switcher blamed the search when there was nothing to find. It also hid the part of a long folder name that
often distinguishes one checkout from another. Elsewhere, Farhelm described plain commands as agents and sent users
looking for host controls without showing where to find them.

### Things you should know

An empty template list now offers Open Templates. Enter in the search field still picks only a matching template. Long
paths keep the end visible. Hover over a session for its host and full folder. Double-clicking the title bar on macOS
follows the system setting. The Linux title bar still toggles maximization.

A command can run an agent without telling Farhelm. The prompts use the launch settings to name what will stop, even if
the executable has a familiar name. The rules for confirmation and restart stay the same.

The waiting sound and the empty Waiting list explain which prompts Farhelm detects. Any agent can also report that it's
blocked. The separate Agent is blocked switch controls ntfy alerts for those reports.

When the next step is in a host's menu, Open Hosts takes you to that host and focuses its menu button. You still choose
the action there.

### Open questions and possible follow-ups

These six reports could be addressed with information already available to the app. The waiting sound, ntfy and the
empty list now share the same list of supported prompts. I recommend planning one more switcher change next. Mark the
open session in the results so users can see when Enter would take them back to the same place. That marker belongs to a
separate finding outside the six approved here. The switcher changes here only help identify destinations and explain
empty results. Decide separately whether the initial selection should change, since that affects keyboard habits.

### The PRs

- [#7468](https://github.com/scode/farhelm/pull/7468/changes) explains empty results, shows full paths on hover and
  honors the macOS title bar setting.
- [#7474](https://github.com/scode/farhelm/pull/7474/changes) names plain commands and explains waiting detection.
- [#7475](https://github.com/scode/farhelm/pull/7475/changes) opens Hosts from the session card.

### Checks run, reused and skipped

On Linux, 203 switcher, launcher and desktop tests passed. Then 627 command and notification tests passed. A reviewer
found that a short sidebar could hide the links under the Waiting explanation. I added scrolling and verified that Tab
brings both links into view. All 182 follow-up tests passed. All 89 selected host and session card tests passed,
including a click while the displayed host changes.

I checked all changed screenshots in light and dark themes. The first host screenshots used outdated sample advice, so I
updated the sample and checked both themes again. I reused the earlier runtime results where only spec wording, the
screenshot fixture or reference hashes changed. After review, 192 list and switcher tests passed, then 735 tests
covering the wording changes passed. The Linux worker can't exercise macOS's native title bar setting. I skipped the
full platform suite because the changes affect desktop presentation and the selected tests exercise the affected
controls.

The formatting, instruction links, spec, TODO, changelog and test-delay checks passed with existing warnings. Clippy
with warnings denied stopped at the same enum size warning in the protocol crate before and after the changes. Checking
the GUI alone found two enum size warnings and two unnecessary clones in four unchanged files. A supplemental GUI run
excluding those two lint categories passed before the final review fixes.

#### Linux worker evidence

Ran `python3 scripts/record-test-run.py` around `cargo nextest run --locked -p farhelm-gui --lib -E FILTER` for the
selections below and `python3 scripts/check-gui-goldens.py --jobs 16 --update` for screenshots.

- `19518a3c` switcher, launcher and desktop · `dea0dee2-49cb-400d-8b7c-0db7f086f3a9`
- `19518a3c` switcher screenshots · `7c161ccd-88b6-446f-b3bd-652700dc770e`
- `79d23ee9` commands, filters and notifications · `5ff25d64-62ee-4c27-9647-ba7401c28ef1`
- `518a90dc` filters, Restart, header and card · `bf274049-c34b-42cd-9451-b98a39d7267c`
- `518a90dc` filters and Settings screenshots · `cbcce93f-1b9e-46c5-be7b-7a5746aabef1`
- `e0849fae` hosts and session cards · `c2b43cab-749c-4fcf-b358-8e1145d5bef9`
- `8c063d3b` original host screenshots · `58c793e4-7671-428c-8d55-22a9f25e3be0`
- `e9c7bc88` corrected host screenshots · `36747b01-b1d8-47bd-9be6-68aa9fad2c14`
- `f0fc5da2` list and switcher corrections · `b9d46724-7d7c-42a5-869a-b6b58ceada6c`
- `8be20921` combined screenshots · `3a7ca9f5-22a7-4a1a-b7fc-8883ab4b496e`
- `31fccf2e` wording checks · `2682d35f-88c1-44e8-b192-562ff8a73ee5`
- `31fccf2e` final Settings screenshots · `e622764f-141d-4e9b-86d1-d277b9a3b695`

### Review gate

Astra reviewed each draft at medium effort. The combined spec review led to two changes in the app. A different list
order now returns the empty result to the top. In the switcher, a container's recipe and host keep their own text
directions. I also clarified the Stop and Waiting rules and recorded where notification settings get the list of
supported agents. Two independent reviewers verified the corrections.

Gemini 4 Neon reviewed all three drafts together at high effort. I applied all nine suggestions, including making clear
that Replace runs the same command again and that duplicate host remedies are in Hosts. I verified the wording and the
six changed Settings screenshots locally against the reviewed behavior. Only screenshot references changed after the
last test run.

### Landing

The Hosts panel changes on main let you tell two hosts with the same short name apart. I kept that distinction in the
empty Waiting list alongside the explanation of which agents report waiting. When a host deletion fails, the session
card now tells you to look for Retry in that host's menu in Hosts. The wording review cleared the combined instruction.

The other plan in this round adds session names and paths to cleanup warnings. It uses the session you confirmed, even
if a filter later hides the row. The changes to how Delete and Replace describe plain commands leave that choice alone.
Main's terminal changes and test updates didn't change the switcher's keyboard handling.

Independent readers compared the two plans with main. Three reviewers checked this stack against the specifications. I
aligned the summary with the existing requirement to bring the right host into view and focus its menu button, and
replaced comments about what Stop, Restart and Replace guarantee with pointers to the rules. I checked those changes
locally, along with a correction to a test that expected the old Update instructions in Hosts. The review also caught a
count that was one too high after both sides removed items from the same list.

I reused the executor's switcher and desktop selection with `cargo nextest run --locked -p farhelm-gui --lib` at
`19518a3c` (`dea0dee2-49cb-400d-8b7c-0db7f086f3a9`) for the unchanged title bar handling. Linux still can't exercise the
native macOS setting. I reused the combined screenshots at `8be20921` (`3a7ca9f5-22a7-4a1a-b7fc-8883ab4b496e`) and the
Settings update at `31fccf2e` (`e622764f-141d-4e9b-86d1-d277b9a3b695`) from
`python3 scripts/check-gui-goldens.py --jobs 16 --update`. The empty list scene has no matching host names and the host
scenes don't show a failed deletion.

For both plans I ran `git diff --check`, `cargo fmt --all -- --check`, `dprint check` on changed Markdown,
`python3 -B scripts/spec-for check`, `python -B scripts/check-test-sleeps.py`, `python3 scripts/check-agents-md.py`,
`python3 -B scripts/todo-picker.py check` and `python3 releasing/check-changelog.py format`. I joined wrapped lines in
the release drafts. I skipped another strict Clippy run because of the existing protocol warning and the full workspace
tests because the changes overlap in the session list and host controls.

The first combined build ended with exit 143 before testing (`451ca1db`, run `70411148-ecc8-407f-b7bf-d743c6b03433`). I
couldn't establish why. After the corrections, I used one build job on Linux. The recorder ran
`cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor --lib -E 'test(/^session_pane::/) | test(/^session_list::/) | test(/^hosts::/) | test(/^notices::/) | test(/^launcher::search::/) | test(trash) | test(waiting) | test(switcher) | test(delete_notice)'`
at `93206710` (run `011c1b54-ae1f-4a28-9eb5-01b78976cf63`). All 2,690 selected tests passed with no runtime skips. The
static checks passed at `d94fdb5e`, which differs only by removing a rule reference from a comment. The instruction
checker flagged two unrelated references and the specification checker reported existing warnings.
