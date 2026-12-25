# The preview of a folded thought can be blank or show raw asterisks

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You open the agent's finished work to follow its reasoning. The folded thoughts read `thinking:` with nothing after the
colon, or `thinking: **Checking the config**` with the asterisks showing. With blank previews you have to open each
thought to find the one you want, while the reply right below shows the same Markdown properly.

## Details

The header of a thought is the first line of its text, blank or not
(`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2296-2305`), and it is drawn literally, while only replies have
their Markdown read. A tool's title takes its first line the same way (`transcript.rs:2331-2335`). The user's own
prompts already use `first_prompt_line`, which skips blank lines (`transcript.rs:2894`).

Verify with a thought whose text begins with a line break. Fix: use the first line with visible text for the preview,
and read bold and code in thoughts as in replies.

Suggested bucket: `other`. Confidence: confirmed for the drawing. The unverified premise is how often Antigravity's
thoughts begin that way.

Possible cover: R-F20D9 asks for a dim first-line preview and doesn't say what an empty first line gives.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
