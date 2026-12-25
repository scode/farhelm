# Joined emoji and ordinary Persian text show codes such as <U+200D> in titles and agents' replies

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm spells out characters that draw nothing, so that nobody can hide text with them. Two of them are part of
everyday writing: the joiner inside many emoji (a woman technologist, families, the rainbow flag) and the non-joiner
that Persian spelling needs inside many words. A user who names a session "👩‍💻 api" sees "👩<U+200D>💻 api" in the
sidebar and header, as if Farhelm had damaged the name. Someone who works in Persian with an agent in the Farhelm
interface sees codes inside many words of every reply, and copying a reply copies the codes.

## Details

Confidence: confirmed from source, not run. Suggested bucket: `high`. For emoji the harm is moderate. For Persian in the
Farhelm interface the replies are badly degraded all the time.

At the reviewed commit `is_presentation_unsafe` (`crates/farhelm-proto/src/text.rs:102`) lists U+200B to U+200F, and
`escaped_units` (`:136-147`) spells each of them out. `HostText::from_host` uses it for every value from a host
(`crates/gui/farhelm-gui/src/host_text.rs:99-103`), and session titles count as such even when the user typed them. The
replies of a directly integrated agent follow the same table (R-TVR0D), and a copy holds the escaped text.

Later main narrowed the rule but not this case. Commit `03639bf83` leaves one emoji selector (U+FE0F) alone after a
character that has an emoji form (`shown_chars` in the same file). A joined emoji therefore keeps its selector and still
shows the joiner as a code.

Terminals are not affected, because their output is exempt.

Fix: leave U+200D alone between two emoji, each optionally followed by a selector or a skin tone, and leave U+200C and
U+200D alone between letters of scripts that use them, as Unicode's rules for identifiers allow in context. Spell them
out everywhere else. The decision needs the neighboring characters, which `shown_chars` already has. Identities that
users compare have their own stricter spelling and do not change.

Possible cover: R-07RYQ (`CONTRACT/security.md`) says that every character Unicode draws as nothing is spelled out, with
the emoji selector as the one exception, "since it is part of an emoji the user sees". That reason fits the joiner too,
and the rule does not say that joined emoji or Persian spelling shown as codes is accepted. So the fix changes the rule
and needs the maintainer's decision. `pasted-line-endings-lock-prompt.md` concerns the same characters locking a text
field, and not how they are shown.

This came from the whole-product user-experience review, by source reading only.

Some Hindi and other Indic spellings need these characters too. No setting changes the display, and nothing explains the
code. The test `old_history_without_a_record_shows_a_joined_emoji_escaped` in
`crates/gui/farhelm-gui/src/direct_agent/tests.rs` pins the present look for old prompt history. Approval requests may
deserve to stay fully escaped.
