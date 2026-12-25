# A host finishing its update closes the session menu the user is reading

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After a release, four remote hosts update one after the other. The user opens a session's menu to look for a command. A
host finishes, the menu closes, and all the sessions jump up by a row. They open the menu again, and it can happen again
with the next host. Nothing connects the closed menu with the hosts.

## Details

`attention_frame` compares what the host list draws with the last frame and, on a difference in rows or words, calls
`attention_moved`, which closes the open row menus and the marked menu
(`crates/gui/farhelm-gui/src/session_list/attention.rs:534-549`, 607-613). The list sits above the sessions in the same
column, so its height moves all of them.

The test `menus_below_close_when_the_list_moves_and_stay_through_progress` in
`crates/gui/farhelm-gui/src/session_list/attention/tests.rs` pins it. Fix: while a session menu is open or the pointer
is over the rows, hold back changes of the host list's height, or move the menu with its button.

Bucket: `other`. The user can open the menu again, and nothing is done by itself.

Confidence: confirmed from source. How often it interrupts someone depends on the number of hosts. The cited code is
unchanged on main at `f3cacd97a`.

Possible cover: R-M37S7 (`CONTRACT/hosts-ui.md`) says that a change "moves everything under it, so it closes the rows'
menus". That explains why the menu cannot stay where it was. It does not say that the interruption is accepted.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
