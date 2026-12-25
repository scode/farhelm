# After an app restart, a recalled slash prompt has codes in its text

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You restart the app, open a session and press Up to repeat yesterday's `/review` prompt, which had a combined emoji in
it. The emoji comes back as two emoji with the code `<U+200D>` between them. Pressing Enter sends that to the agent.
Before the restart the same recall was exact, so the difference looks random. People who write Persian, Hindi and other
scripts with joining marks can meet it in ordinary words.

## Details

The app remembers which command name each recent prompt went out under, but only until it closes. Without that record
`put_back` (`crates/gui/farhelm-gui/src/direct_agent/slash.rs:872-917`) can't tell where the command's name ends. If
anything invisible follows the first word, it spells out every such character in the first line, up to 256 bytes, the
user's own included, and Enter sends the text as shown. Only prompts that begin with a slash are affected.

The tests `old_history_without_a_record_shows_a_joined_emoji_escaped` and the unit test for `put_back` in
`direct_agent/tests.rs` pin it. Later work on main stopped spelling out the selector that follows some emoji. The joiner
is still spelled out and sent.

Fixes that keep hidden characters visible: when an entry is sent unedited, send its original text and escape only what
is shown, or have the host's copy of the prompt carry the command's name.

Confidence: confirmed from source.

Suggested bucket: `other`. It is narrow, but it changes what the user sends.

Possible cover: `R-51AQN` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` says that the stretch "goes in
escaped, the user's own characters there included, and is sent as shown", and `R-67S0N` agrees. The reason, that the
agent's hidden characters must not go unseen, concerns what is displayed. Only a test comment calls the sending an
accepted cost.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
