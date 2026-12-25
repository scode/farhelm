# Opening the list of tunnels puts the keyboard on Close all, so the next Enter or Space closes every tunnel

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You are typing to an agent and click the tunnel button to see which port is which. The list opens and takes the
keyboard, with Close all highlighted, although it is the last item. If you go on typing, the first Space or Enter closes
every tunnel of the session, with no question. The browser tabs that used them stop working. To get them back you must
find each printed link again, and each page normally returns under a different port.

## Details

`toggle_list` in `crates/gui/farhelm-gui/src/terminal/tunnels.rs:815` creates the handle where the list's focus starts
(line 823), and `TunnelList::render` gives that handle to Close all (`.focus(&self.start)`, line 1465), below the rows
and their close buttons. The test `the_pill_opens_its_list_and_escape_returns_focus_where_it_was`
(`crates/gui/farhelm-gui/src/terminal/attached/tests.rs:7878`) checks that focus is on Close all after a mouse click on
the button.

The item runs the same handler for a key as for a click. Its keyboard guard
(`crates/gui/farhelm-gui/src/components/menu_item.rs:290-300`) only covers a highlight the pointer has just moved.
`Tunnels::close` then closes everything shown without confirmation.

A fix: start focus on the list itself or on a harmless control, and leave Close all to Tab or a click. If rows get an
Open action (recorded separately), the first row's Open is a natural start. Escape and Tab must keep working as R-Z7T07
says, and the test above changes with it.

Confidence: confirmed from source and from the test's assertions, which were read and not run.

Suggested bucket: `other`. What is lost is the open pages' addresses, which the user can recreate.

Possible cover: R-Z7T07 says how Escape and Tab behave in the list and R-SGXW9 that Close all exists. Neither says that
focus starts on it.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.
