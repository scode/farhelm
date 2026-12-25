### What this was about

Adding and managing a host asks questions, opens menus and shows messages. In nine places these didn't do what they
showed. A click could land on another command than the one you aimed at, because the menu had changed underneath. An
Enter could take a machine over from another Farhelm after a click on the question's text. A refused command could leave
its only message in Hosts while you were looking at your sessions.

On 2026-12-24 you decided to fix all nine: a stray click or key must not turn into another action, advice that can't
work gets corrected, and what Farhelm refuses or drops is reported where you are, or in a notice if you moved on.

### Things you should know

**Questions in Add host and Host settings**

- After a click on the text of the take-over question, or of the one about discarding unsaved host settings, Enter
  cancels.
- If Add finds that another Farhelm manages the machine after you turned to something else, the dialog says that
  pressing **Add** again takes it over.
- The question that sets up a host again closes when that host is removed.

**A host's menu**

- It closes when its commands change while it is open, as a session's menu does. It stays open when a command only
  becomes greyed, and its title keeps the words it opened with.
- **Update and Re-run can now refuse to start.** Because the title stays, it can name an old address after a new one you
  saved took effect. Update and Re-run in that open menu then don't start. A line in Hosts says why, and while Hosts is
  closed a notice leads there. The plan didn't foresee this; the code review found it.
- When only **Remove**, **Delete** or **Uninstall** can act, it no longer starts on one of them, but on its first
  command, which is greyed. If you open the menu of an idle host with Up, it still starts on its last command, which is
  Remove or Delete, because Up asks for the end of the menu. The plan kept that.
- **Retry** does nothing if it was drawn as a reconnect and has since become a repeated deletion, or the reverse.

**While a session is starting**

- The commands that have to wait are greyed and say so, in the menu and wherever else they appear: **Update** and
  **Update all** in Hosts, **Sign in** where it retries the connection, **Remove** in the dialog that explains a
  refusal, and the button that confirms an uninstall. Screen readers get the reason too.
- Only a session started from this window greys them. While one starts that an agent or another window started, the
  commands work as before.
- The greyed **Update** in a host's row can still be reached with Tab, so that a keyboard user gets the reason.
- **Add** in Add host, and the buttons of an open setup or removal question, stay available and give the reason when
  pressed. The plan decided that.

**Review host on an agent's card**

- Pressing it again while its own Add host dialog is open does nothing. The card used to tell you to close the open
  dialog, and closing it denies the agent's request.
- When the dialog of another waiting request is open, the card says: "Add host is already open for another request.
  Finish that request first: closing the dialog denies it." The plan had "Another agent's", but one agent can have two
  requests waiting.

**New notices, while Hosts is closed**

- A new host's setup that didn't start says so, with a button that opens Hosts.
- A "don't ask again" that couldn't be saved says so, with a button to the setting.
- A command on a host that was refused, didn't start or has to be chosen again: "An action on build-box didn't finish.
  Open Hosts for details." The button shows that host's row. **Update all** has one of its own. A refused Update or
  setup of a listed host has none, because it already marks the host in the sidebar.
- With "Remove hosts without asking" on, a refused Remove now opens a dialog with the reason. Before, the reason was
  only in Hosts.
- The dialog that offers **Forget this host** after a refused Remove closes when that host is gone, as the question
  before it does.

### Open questions and possible follow-ups

- **A line in Hosts can go on blaming a session start that is over.** If a command didn't start because a session was
  starting, the line at the top of Hosts stays after the session has started. The new notice that leads to it stays as
  well. It is out of date, and nothing is lost by believing it. This case was added to one of the findings only after
  you had decided it, so your decision doesn't cover it and I left it out. It is queued for triage as
  `launch-refusal-line-outlives-launch.md`. I recommend showing the line only while a session is starting, which is a
  small fix.
- **Cancelling the sign-in of an Uninstall posts a notice.** If you choose Uninstall, Farhelm asks for an SSH sign-in,
  and you cancel that, a notice says that the action didn't finish, although you ended it yourself. The new rule about
  these notices says that every such result posts one. Telling a cancel from a failed sign-in needs a new piece of state
  for this one press. I recommend leaving it.
- **A failed uninstall is still reported only in Hosts.** An uninstall that starts and then fails posts no notice. The
  sidebar just stops showing "Uninstalling", so you can believe that Farhelm is gone from the machine. The plan left it
  out because your decisions here cover commands that are refused or don't start, not a run that fails partway. It is
  queued for triage as `failed-uninstall-reported-only-in-hosts.md`. I recommend giving it a notice of its own, which
  can lead to the host's row the way the new ones do.
- **The docs page about agents' requests names a button that doesn't exist.** It says **Open add dialog**, and the app
  says **Review host…**. That was so before this plan. I left it because code changes don't edit docs pages. The next
  docs refresh should correct it.

### The PRs

- #6565: the questions keep focus on **Cancel**, say how to continue, and close with their host.
- #6566: a host's menu closes when its commands change.
- #6567: the menu no longer starts on Remove when nothing else can act, and Retry does only what it showed.
- #6568: no advice to close an agent's own Add host dialog.
- #6569: host commands that have to wait for a session start are greyed and say why.
- #6570: a notice when a new host's setup doesn't start, or a "don't ask again" isn't saved.
- #6571: a notice when a command on a host is refused after you moved on.

### Checks

The builds and tests ran on a rented Linux machine, the pictures on the development machine.

- The whole stack before the last wording fixes: 2881 tests passed, covering hosts, menus, questions, notices, sign-in,
  the session list, approvals, settings and the launcher; run `0e07dd79-31c2-459f-b54d-eee81a4a6257`.
- Each PR built and tested alone, the last four after the wording fixes. The launcher's tests are not in these runs:
  they all ran with the whole stack, and the wording fixes don't touch the launcher. All pass:
  - #6571: 2042 passed; run `56d4ac98-1a4d-4d4f-b7b0-15eecc17d880`.
  - #6570: 2034 passed; run `a9f32e6b-6c47-471e-b32f-8668d42c961d`.
  - #6569: 2027 passed; run `1e355eb8-72c8-4406-89c5-53da36281fa1`.
  - #6568: 2018 passed; run `cb9b518f-4e57-4533-ad08-89a64a335974`.
  - #6567: 2015 passed; run `6c748839-4c72-4584-9662-cb7b3d55e60a`.
  - #6566: 2014 passed; run `cddc9694-019a-41fc-8c90-e8f44fe7bc86`.
  - #6565: 2010 passed; run `bb64c70d-e11a-47ed-b4c2-1a6977dae664`.
- The app's reference pictures of hosts, menus, dialogs, questions, notices, settings, approvals and the session list
  (`check-gui-goldens.py`): all match, before the last wording fixes, which no picture shows; run
  `21818725-514d-488a-96ac-623478e20d11`. There is no picture of the new notices or of the greyed commands: they use the
  look of the existing ones, and the pictures don't show every notice.
- Clippy, tests included: clean, for the whole stack and for each PR. The changelog format check and the test sleep
  check: clean. `spec-for check`: 0 errors.

Reused: none. Skipped, with the reason:

- The tests of the rest of the app, the helm and the supervisor: nothing in them changed.
- The end-to-end tests and a real host: every change is in what the app draws and sends, which its own tests run against
  a fake helm.
- The Mac and the installer: nothing in the change is specific to them.

### Reviews

- **Code review** (Opus, high effort), once per PR, and once for the fixes made after the reviews. It rated nothing
  high. Its most important findings: Update and Re-run could go to an address the menu didn't show (#6566), and Enter on
  the greyed **Remove** in the refusal dialog removed the host as soon as the session had started (#6569). Everything is
  fixed, except the notice after a cancelled uninstall above and one optional test. Choosing a command on a host takes
  that host's older notice away, and only Retry is tested for this. I left the others untested, because they all call
  the same function as they start.
- **Spec-compliance review**: reviewed clean for the whole stack, then corrected locally: after it, only the wording of
  a few messages changed, and no rule quotes those. Before that, the five PRs that change rule texts were reviewed one
  by one. Their findings are fixed. The most important one: Update and Re-run didn't say why they did nothing after an
  address change.
- **Rule texts.** You approved two texts word for word, about when a menu or question closes by itself and about which
  messages have a button to a setting (R-2805S, R-9BKQW). Both are in place. Two others also carry words that other
  plans had added since (R-X9EF2, R-V5WP6). Two differ from what the plan proposed, and the rest are as proposed:
  - The rule about **Review host** says "another waiting request" where the plan said "another agent's" (R-G4PW5), for
    the reason above. Its summary now also says that the reason names the other request.
  - The rule about what waits for a session start says "every launch this window sent" where the plan said "every
    launch" (R-X9EF2). That is what the app has always done.
- **Four rules changed that the plan didn't list.** Three name the menus that close by themselves, and would have been
  untrue without a host's menu (R-V4P1S, R-KR9GC, R-PZA4M). The fourth says that a host's open menu keeps the title it
  opened with, because it is the exception to "the app shows the newest state" (R-H800G). None changes what you decided.
- **User-facing text review** (Gemini 4 Neon, high): seven wording fixes, all applied, one of them shortened. The
  notices about a "don't ask again" now name the setting to turn on, and the notice about a command says "didn't finish"
  where the plan had "needs another look". You hadn't approved these words one by one; the plan left them to this
  review.
