# The docs promise merged choices after a template conflict, but New opens without them

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The guide to launch templates says that if a combined launch "hits a conflict", Farhelm opens the session launcher "with
the merged choices already filled in". A user who combines a Claude template with one that sets a Codex model gets New
with a refusal and its ordinary defaults. The agent, folder and everything else from the queued templates are missing,
and they have to start again. A misspelled name in a sequence does the same.

## Details

The sentence is in `website/src/content/docs/docs/using/launch-templates.mdx:185`. A template that does not apply makes
`on_the_page` (`crates/gui/farhelm-gui/src/templates/dispatch.rs:408-441`) show New on its untouched prefill, and an
unknown or ambiguous name goes through `refused` (`:137`) to a plain New. The sentence is true for an incomplete setup,
for a YOLO question, and for a refusal that comes from the host after the choices were merged.

Fix: correct the sentence, or change the behavior to keep the templates that did apply and name the one that did not.
The second is kinder to the user but touches R-94924.

Confidence: confirmed from source, not run. The guide's "conflict" may have meant one reported by the host; that is the
unverified premise. Suggested bucket: other; a documentation error with a small cost. Possible cover: R-94924 says that
a refused template applies nothing and R-2CBD0 is about the behavior too; neither covers the guide's sentence. The page
is edited only by docs work, so a fix belongs there.

Source: the whole-product user-experience review of the commit above; source analysis only.
