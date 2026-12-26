# The custom agent page tells users to check docs it does not link to

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Adding a custom agent means implementing a small contract in one's own program: a resume flag and a command that reports
the conversation. The page mentions both in a sentence each and tells the user to "check the custom agents docs for
updates". There is nothing to click. The Checkouts page does link to its documentation.

## Details

`CONTRACT_NOTE` (`crates/gui/farhelm-gui/src/settings/custom_agents.rs:37`) is drawn as plain text
(`crates/gui/farhelm-gui/src/settings/custom_agents.rs:1076-1080`), beside `RESUME_HELP` and `REPORT_HELP` (lines
35-36). The Checkouts page has a link button for the same need
(`crates/gui/farhelm-gui/src/settings/checkouts.rs:90-97`). The only way from the app is the `?` menu's Documentation,
which opens the front page of the docs (`crates/gui/farhelm-gui/src/help_menu.rs:81`). The page to link is
`website/src/content/docs/docs/agents/custom-agents.md`, which links on to the contract.

A fix adds a link button next to the note, built as on the Checkouts page.

Confidence: confirmed from source.

Suggested bucket: `other`. It is a convenience during setup.

Possible cover: none found. `R-3QHX9` and `R-EQ1X3` describe the contract page and the command that prints it.

This came from the whole-product user-experience review. It was read in source, not run.
