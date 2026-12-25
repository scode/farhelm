# Help text under many settings can't be found by a screen reader

Reviewed commit: 28ea66844ed25142d86ef08f81b6afeca15c4334

## TLDR

Many settings have a line of help under them that a screen reader doesn't find at all. Among them are what a host's
GitHub token replaces, why a recipe can't be deleted, that Farhelm never deletes leftover containers by itself, and that
saving a host's tunnels reconnects it. Someone who uses a screen reader doesn't learn that the text is there.

## Details

Bucket: `other`. Explanations are missing for screen reader users. The controls themselves have names, and some of the
help is repeated in a control's own description.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; not reproduced.

Coverage check when recorded: partly covered. These lines are left out here.

- PR 8 of `plans/queue/screen-readers-hear-changes.md` fixes three: that changing the alert server clears the saved
  token, why a credential's Delete is unavailable (both `settings-token-clear-warning-silent.md`), and the sentence
  under a recipe's tunnels (`recipe-tunnel-access-warning-silent.md`). It lists "the other `choices::help` texts" as not
  built.
- `template-hint-and-loading-lines-silent.md`, planned in `plans/queue/template-editor-refuses-bad-values.md`, covers
  the three "Loading…" lines of recipes and credentials.
- `recipe-tunnel-access-warning-silent.md` mentions the reconnect line on the host's tunnels page and does not count it,
  because Save's help says the main point. Its outcome doesn't cover the line. No TODO.md or BUGS.md entry covers the
  rest.

Location: `crates/gui/farhelm-gui/src/settings/choices.rs:706` (`help`). Paths below are relative to
`crates/gui/farhelm-gui/src/`.

`help` returns a `div` with its words as a plain string, without an id, role or name. GPUI reports only elements with a
role (`vendor/gpui/src/elements/div.rs:2019`), and text has one only when it has an id
(`vendor/gpui/src/elements/text.rs:183`). Of its 42 uses, three add a role and a name (`settings/choices.rs:144`,
`settings/tensorlake.rs:288`, `settings/recipes/editor.rs:1139`), and six are covered above. The other 33 are silent.
These say the most:

- `settings/recipes/editor/users.rs:208`: a recipe can't be deleted while a host uses it, and what to do.
- `settings/containers.rs:590`: Farhelm never deletes leftover containers automatically.
- `settings/recipes/editor.rs:1328`: when a change to a recipe takes effect, also for existing sandboxes.
- `settings/tensorlake_ssh_key.rs:267` and `:333`: the helm has no SSH key yet, and Farhelm can't check that the key is
  registered.
- `settings/recipes.rs:770` and `settings/credentials.rs:546`: "No recipes yet." and "None saved."

Host settings has its own copy with the same defect, `help` in `hosts/settings.rs:2235`:

- `hosts/settings/tunnels.rs:423`: "If this host is connected, saving changes reconnects it without stopping running
  sessions. If it is offline, the new tunnels take effect the next time it connects." Save's help (`:242`) says only
  "Save these tunnels and reconnect the host if connected". The page's introduction (`:421`) is silent too.
- `hosts/settings/credentials.rs:1001`: sessions get the GitHub token, and Git uses it "instead of your own credential
  helpers". Also `:873` and `:1008`.

Add host has a third copy (`hosts/add.rs:1474`), used for the help under its fields.

What the rules say: R-R6TZG (`CONTRACT/keyboard-focus.md`): "All consent, warning and status text shown in the desktop
app is exposed to assistive technology". It doesn't name help text. The lines that state a consequence or a state fall
under it by my reading; "Shown beside the name when you choose a recipe." does not. R-R42A3's known gaps name approval
text only.

Verify: open one of these pages in a window test and look for the words with `test_support::label`. By reading, no
element has them.

Fix: `card::help` (`settings/card.rs:113`) already does it right, with an id, the label role and the words as the value.
Use it, or give the plain helpers an id and the same role, so that no caller can leave it out. `card::help` sets the
lines about two pixels closer together, so reference pictures may change. Callers that name their line themselves, or
draw it inside a named status (`hosts/settings/tunnels.rs:379`), must not end up reading it twice. Best done after PR 8
of the plan and PR 4 of `template-editor-refuses-bad-values`, which edit six of the lines.

Confidence: confirmed from source; no screen reader was run. That some of this help counts as warning or status text is
my reading.

Possible cover: none found.
