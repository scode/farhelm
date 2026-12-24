# While a launch is pending, the quick switcher's New, template and Quick launch rows silently do nothing

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

During a pending launch or host change the user can open the quick switcher, type a name and press Enter on 'New session
named X', or pick a template or Quick launch. The rows look usable, but the switcher just closes. Nothing opens, the
typed name is lost and nothing says why.

## Details

Bucket: `other`. A typed name and a repeated action are lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-nav-3/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-SETXJ says these picks 'do nothing while the launcher is busy'. It gives no reason, does
not cover the New row, and conflicts with the product rule R-0GZCQ. (crates/gui/farhelm-gui/src/templates/INTERNALS.md
R-SETXJ)

Location: `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:841`

`Mode::Sessions` deliberately opens while the launcher is busy (`quick_switcher.rs:391-400`; R-WTM2M). `new_row`,
`quick_row` and `template_row` draw no disabled state. `pick_new` (:841-854) closes the layer first, then calls
`open_new`, whose false result goes nowhere (`session_list.rs:1420-1435`). `hand_off` (:788-803) does the same for
templates and Quick launch: `pick_from_switcher` (`templates/dispatch.rs:307-310`) and dispatch (:118-130) return
silently when `on_page` is false. `on_page` also covers a refused launch waiting behind its notice, a state in which the
New row does work (`launcher/entry.rs` `open_with` -> `open_waiting`) but templates and Quick launch do nothing.

Other triggers, all of which show it: the heading's New is disabled (`session_list.rs:1047`, 1364); Welcome's Start is
disabled (`welcome/content.rs:82`, 99); the row menu's, header's and interrupted card's Clone / Restart with / Replace
with are greyed with 'Wait for the pending launch to finish' or the host-change words (`session_list/menu.rs:890-900`,
`availability.rs:334`), whose docs say 'a greyed launcher trigger always says why' and that silent refusal was the old
app's behavior. `entry::new_available`'s docs ask every surface drawing a New trigger to draw it disabled while false.

Rules: R-0GZCQ (a dialog never closes as though a failed operation succeeded; none of its listed exceptions covers this)
and R-KJ5VF (controls that do the same operation behave identically). `tests.rs:1639-1667`
(`a_refused_new_closes_the_switcher_and_returns_focus`) pins the silent close and would have to change.

Fix: draw the three kinds of row unavailable with `launcher_wait`'s words, and leave the switcher open on Enter; for
templates and Quick launch use the `quick_launch_available` condition.

Reviewer's suggested bucket: other (a typed name and a repeated action are lost).

Confidence: confirmed by source; no test was run.

Possible cover: R-SETXJ (`crates/gui/farhelm-gui/src/templates/INTERNALS.md`): picks 'do nothing while the launcher is
busy'. It gives no reason and does not cover the New row, and it conflicts with R-0GZCQ, a product rule, which governs
under R-STXSN.
