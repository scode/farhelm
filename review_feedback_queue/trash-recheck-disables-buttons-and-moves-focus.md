# While a host frees Trash space, the dialog disables every Delete every three seconds and moves focus

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After deleting something large from the Trash, the dialog stays open while the host removes the files. During that time
the other Delete and Retry buttons, on every host, switch off and on again about every three seconds, and so does Delete
all. A click at the wrong moment does nothing. A keyboard user who has moved to a Delete button loses their place each
time: focus jumps to another control, and does not come back.

## Details

Bucket: `high`. Borderline `high`/`other`. After any large deletion the dialog's buttons are usable for only about two
seconds at a time, and a keyboard user loses their place on every cycle. No data is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-misc-3/l5`, `gui-misc-4/l5`. Source and contract analysis only, unless the
text says otherwise.

Coverage check when recorded: R-HVZFM and R-61PDF make a host's own actions and the global one wait for a settled
listing, which covers the rechecked host's buttons and Delete all while the read is out. R-3N7MJ starts the pause on a
changed failure text or time. None says that an unchanged recheck pauses other hosts' entries or may move focus. R-KR9GC
sends focus to the closest control when the focused one goes, but this one is still there.

Location: `crates/gui/farhelm-gui/src/trash/dialog.rs:398`.

A host that reports removal is read again three seconds after each answer (`trash.rs` `listed`, RECHECK; R-63DS4).
`read` sets `loading`, so its snapshot is `pending`. `layout` (`trash/dialog.rs`, `fn layout`) hashes `host.pending` of
every host, so the start of the read and its answer each count as rows moving and restart the 700 ms settle pause, even
when the listing is unchanged. The pause holds all entries on all hosts (`Allowed::entries` needs `settled`). The host's
own entries and 'Delete all on' are also unavailable while the read is out, and the global Delete all waits through
`all_ready`. With the dialog open these reads measure sizes, which takes up to 2 s on a host with a large Trash
(`checkout_trash.rs:31`). So buttons are usable for about 2.3 s, then off for the read plus 0.7 s, for as long as the
removal runs. `offered` draws an unavailable entry button disabled, not busy, unless a question is returning focus to
it. A disabled button is not tracked for focus (`components/button.rs` module docs), so the coordinator moves focus to
the closest remaining control (`focus.rs` `recover`, `closest_control`), which can be another host's 'Delete all on' or
Close. `release_return_focus`'s own comment names this harm ('disabling the button in the middle of one would move focus
somewhere else by itself') but guards only a control a question returned focus to. R-1AA63: 'Things that finish later,
and things the user did not start, do not take focus'. Nothing is deleted without a press: a misplaced Enter on 'Delete
all on' only opens its question, and one on Close closes the dialog. Fix: leave `pending` out of the settle fingerprint
(rows, notices and question already cover movement), and keep the focused entry's button busy rather than disabled while
a recheck is out, as is done after a question. Verify: read the lines named. An ordering test is: a host reporting
removal, focus on another host's Delete, advance three seconds. No existing test keeps focus on an entry through a
recheck: `closing_a_question_returns_focus_to_a_host_button_that_did_not_ask` covers the after-a-question case only.

Confidence: confirmed from source; not observed running.

Where focus lands depends on the layout, since `recover` goes by distance. Candidates that stay focusable are another
connected host's 'Delete all on' (it waits for neither the settle pause nor this host's read), the footer's Close and
Delete all, and the header's close. Which one is closest in a typical layout was not worked out. The existing dialog
tests that hold focus on an unavailable button all get there through a cancelled question;
`the_archive_list_has_its_own_stop_while_every_action_is_unavailable` never focuses an entry before the read starts. On
macOS, Tab to these buttons needs the system's Keyboard navigation setting or Option-Tab.

A more general form of the fix: draw an entry's or host's button busy rather than disabled while it holds focus,
whatever made it unavailable, as `return_focus` does. Test: focus an entry, let a recheck go out and come back, expect
focus unchanged.

Possible cover: R-HVZFM and R-61PDF make a host's own actions and the global one wait for a settled listing, which
covers the rechecked host's buttons and Delete all while the read is out. R-3N7MJ starts the pause on a changed failure
text or time. None says that an unchanged recheck pauses other hosts' entries or may move focus. R-KR9GC sends focus to
the closest control when the focused one goes, but this one is still there.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. The user's own Delete
moves focus as well, every time and without a slow host. A keyboard user tabs to the third entry's Delete and presses
Enter. While that delete runs, every Delete in the dialog is unavailable, the pressed one included, so focus jumps to
another control and does not come back. Clearing twenty entries means finding the place in the list twenty times.

From source: entries are available only while no delete is in flight
(`crates/gui/farhelm-gui/src/trash/dialog.rs:581-586`). `offered` (`:525-536`) draws an unavailable button busy only
when it is the one a closed question returns focus to, and disabled otherwise. A disabled button cannot keep focus
(`crates/gui/farhelm-gui/src/components/button.rs:477-480`), so recovery moves to the closest remaining control
(`crates/gui/farhelm-gui/src/focus.rs:1447-1471`). Exactly which control that is was not worked out.

Keeping the focused button focusable, as the completion criteria say, fixes the first half. The second half is the entry
leaving the list once the delete succeeds. Focus should then go to the next entry's button, or the previous one's at the
end of the list, without letting a held or repeated Enter act on it.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. The same recheck also
takes the sizes away. While the read is out, the host's header changes from its total to "Measuring"
(`crates/gui/farhelm-gui/src/trash/dialog.rs:797-805`), and every row of that host loses its size (`:1078-1083` draws it
only when the host is not pending). The dialog's total turning "partial" during the same read is a separate item,
`trash-total-turns-partial-while-reading.md`. The user opened the dialog to see which checkout frees the most space, and
that figure blinks away every few seconds until the removal ends.

Nothing explains the dead buttons: each keeps its ordinary hover help, so a press simply does nothing.

A fix keeps the last sizes and the host's total on screen during a background recheck of the same connection. The
recheck does not need to measure at all, since it only asks whether the removal has ended. That would also shorten each
read by up to the two seconds the host may spend measuring (`crates/farhelm-supervisor/src/checkout_trash.rs:31`).
