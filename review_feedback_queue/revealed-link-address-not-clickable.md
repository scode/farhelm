# A named link to a file:// address looks clickable but leads nowhere

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent writes "I updated config.rs", with the name as a link to `file:///home/me/app/config.rs`. It is tinted like
every other link, shows a hand, and its help says "Show the full path or link destination". You click, and the address
appears beside the name. Clicking the address only closes the line again. Nothing says that Farhelm can't open it or
what to do instead. A link to `notes/b.md:12:3` ends the same way, although the same text printed without a name works.

## Details

Every label whose text differs from its target becomes a link that only opens the line, whatever the target is
(`crates/gui/farhelm-gui/src/direct_agent/links.rs:231-235`). Once the line is open, `whole_target` (`links.rs:296-304`)
accepts a path with one `:line` suffix and nothing more, and the path recognizer in
`crates/gui/farhelm-grid-model/src/paths.rs` skips text with a scheme. `toggles_line` (`links.rs:972-978`) then closes
the line on a click on the dead address. The test `only_whole_disclosed_targets_link` (`tests.rs:11671`) pins both dead
targets.

Fix: treat a `file://` address without a host as the path it names, under the usual host check, and drop a column as
printed paths do. Failing that, say beside the revealed address that it can't be opened from here.

Suggested bucket: `other`. The path can be read and retyped. Confidence: likely. The behavior is confirmed from source;
how often Antigravity writes such links is not known.

Possible cover: R-Z6HX9 says "A `file://` address never opens, and Farhelm never treats it as the same file as a path."
It gives no reason and does not mention the dead end after the click.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
