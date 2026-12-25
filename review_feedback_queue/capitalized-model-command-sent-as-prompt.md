# /Model with a capital stops being a command once a value is typed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You type `/Model`, and the menu shows Farhelm's `/model` highlighted. You go on with a space and `pro`. The menu
vanishes without a message, and Enter sends "/Model pro" to the agent, which spends a turn on it. The model hasn't
changed. `/Effort` behaves the same. `/Clear` works while the menu is open and goes out as a prompt once it is closed.

## Details

The list of commands ignores case (`entries`, `crates/gui/farhelm-gui/src/direct_agent/slash.rs:364`). The functions
that decide whether the draft is a choice of model or effort, and what Enter does with the menu closed, compare the name
exactly (`valued` at 272, `typed` at 750-785). The value after the name is matched without regard to case.

A fix is to compare Farhelm's own command names without regard to case in all of these.

Confidence: confirmed from source.

Suggested bucket: `other`.

Possible cover: `R-P8XKC` in the app's direct agent contract says that a draft that is "exactly" one of Farhelm's
commands runs it and any other `/something` is a prompt. It doesn't mention capitals, or that the menu accepts them.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
