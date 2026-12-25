# Copy table gives no sign that anything was copied

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You click Copy table above a table in the agent's answer. The button looks the same before and after, no message appears
and nothing is highlighted. You click again to be sure, or paste somewhere to check. Other copy controls in the app
answer with a check mark and "Copied".

## Details

`copy_table` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:8013-8033`) ends with the clipboard write and changes
nothing that is drawn. It also returns without a word when it no longer finds the table. The button's label is a
constant (`view.rs:7674-7692`). `crates/gui/farhelm-gui/src/components/copy_field.rs:58` has the shared, timed
confirmation used by the session details.

Verify by reading `copy_table`. Fix: show the same timed confirmation on the button, keeping its width so that the table
does not move.

Suggested bucket: `other`. A small doubt with an easy check; the copy itself works. Confidence: confirmed from source.

Possible cover: none that accepts it. The module docs of `components/copy_button.rs` say Copy plan also stays silent.
R-3FK26 and R-0JFPE let a clipboard write fail silently, which makes a sign of success more useful.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
