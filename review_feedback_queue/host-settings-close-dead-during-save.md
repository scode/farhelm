# Close, the x and Escape do nothing during a Host settings save, without a word

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user changes a host's address while an automatic update runs on it, and presses Save and then Close. The button
looks as usual, but nothing happens. They press the x and then Escape, with the same result. For up to 20 seconds the
dialog seems broken. On another section than the one being saved there is no sign of the save at all.

## Details

`dismissed` returns `Dismissal::Stay` while a save is out (`crates/gui/farhelm-gui/src/hosts/settings.rs:336-338`),
without a line and without changing the look or the help of Close. The Save button of a destination or alias goes grey
but keeps the word "Save", and Cancel goes grey too (`crates/gui/farhelm-gui/src/hosts/settings.rs:1914-1933`). The
Credentials section at least says "Saving…".

The wait is long when the helm holds the change for a setup or update on that host
(`crates/farhelm-helm/src/hosts.rs:1106-1115`), or when credentials go to a slow host.

Fix: say "Waiting for the save to finish" when a close is held, and label the button "Saving…" for these two fields as
well.

Bucket: `other`. The wait is bounded and nothing is lost.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-VJ0D4 and R-DBKX9 require the dialog to stay open, and R-F39XV says that such a wait is not a defect
on its own. None says that it may go unexplained. The plan `host-settings-keep-edits` changes switches only and says
that saves of a field, folder, credentials or tunnels "keep today's behavior (the dialog stays and the user closes it
again)". That keeps the hold and does not discuss the silence.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
