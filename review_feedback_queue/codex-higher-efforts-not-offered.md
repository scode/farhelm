# Codex's higher reasoning efforts are missing, and nothing says they exist

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Some Codex models support reasoning efforts beyond "high". The launcher's Effort choice for Codex stops at high, for
listed and custom models alike. A user who normally works at a higher level sees no such button and no explanation, and
may pick High, believing it is the most they can get. Leaving Effort on Default would let their own Codex configuration
decide, but the form does not say so.

## Details

Bucket: `other`. The session works, at a lower effort than the user wanted, and there is a way around it.

`CODEX_EFFORTS` (`crates/farhelm-helm/src/launches.rs:34-39`) is low, medium and high. Its comment calls this
"deliberately compact" and says that Codex advertises broader choices for some models. The helm refuses other values,
and the command line's refusal lists the three. The launcher draws one button per level
(`crates/gui/farhelm-gui/src/launcher/view/choices.rs:493-563`). Default is described only as "Use the agent's default
reasoning effort" (`permission/words.rs:52`).

Workarounds: set the effort in Codex's own configuration and leave Default, or use the Command tab.

Verify: check which levels the current Codex accepts for the models in Farhelm's catalog, then compare with the list.

Fix: offer the levels that the chosen model supports, as is done for Claude. If the short list is kept, say in Default's
help that it uses the effort set in the user's own Codex configuration, which may be higher.

Possible cover: the code comment shows that the short list is deliberate, but no rule in the spec states or accepts it.
The docs page `website/src/content/docs/docs/agents/codex.md:28` lists the three levels and says to leave the field
blank otherwise.

Confidence: confirmed from source that only three levels are offered. That Codex supports more is taken from the comment
and was not checked against a current Codex.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
