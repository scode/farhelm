# Typing 'claude code', 'shell' or 'terminal' in the launcher only offers to name the session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A new user is asked to type an agent, types "claude code", the product's own name, and presses Enter. The session is now
named "claude code" and no agent is chosen. Someone who wants a plain terminal types "shell" or "terminal" and gets the
same, although the results list Bash and Zsh under a heading that says "Shells".

## Details

An agent matches only when its lowercased label contains the typed text (`harness_word`,
crates/gui/farhelm-gui/src/launcher/search.rs:510, used in the harness rows of `search`). Claude's label is "Claude", so
the longer "claude code" does not match, and Bash and Zsh match only their own names. The text then reaches the name
fallback (crates/gui/farhelm-gui/src/launcher/search.rs:868-869), unless a folder or recent setup contains it.

To verify, call `search` with no agent and each of the three queries.

A fix would give agents a few extra search words. The settled `trailing-launcher-search-farhelm-picks-antigravity.md`
considered explicit search words too, but ranks an agent matched only by the words in parentheses after its name lower
instead, so there is no mechanism to share yet.

Confidence: confirmed from source. Bucket: `other`; Launch then says that an agent is missing, and the example chip
shows `claude`. R-1EK0W specifies the words `bash` and `zsh`, and R-CZ78B the fallback; neither accepts this. This
finding came from the whole-product user-experience review and was read from source, not run.
