# The voice preamble accepts only plain English letters, and its error does not say what is wrong

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The voice preamble is the text Farhelm sends to the agent with every dictated prompt. A user who dictates in German,
French or Japanese wants to write it in that language, or to ask for answers in it. Settings refuses to save any
accented or non-Latin letter. The help under the field does not mention this, so they learn it after writing the text.

English users meet the same refusal through a pasted curly apostrophe or long dash, or by pressing Enter at the end,
which adds a line break that cannot be seen. The error lists the allowed characters but does not say which one is wrong
or where.

## Details

`VoicePreamble::parse` (`crates/farhelm-proto/src/voice.rs:114-131`) accepts ASCII letters, digits, spaces and
`. , : ; ! ? ' " - _ ( ) /`. The helm repeats the check when it stores the preference and on import. The comment there
gives a reason only for control characters: "A trailing newline could submit the prompt on a terminal even when Farhelm
withholds Enter." That does not apply to letters.

`PREAMBLE_HELP` (`crates/gui/farhelm-gui/src/settings/voice.rs:28-29`) says only "Use a single line of up to 2,000
characters." The field is a growing box, three rows tall (`settings/voice.rs:371`), in which Enter types a line break
(`components/text_input.rs:620-632`). Pasted line breaks are kept for validation on purpose (the comment on
`Preamble::new`).

Fix: allow printable text in any language on one line. Refuse control characters, line and paragraph separators and
invisible formatting characters. Count characters instead of bytes. Make Enter do nothing in this field, or drop
trailing line breaks on Save. Name the refused character in the error. If the English-only list has to stay, say so in
the help.

Confidence: confirmed from source. Suggested bucket: `other`. The field is optional, the draft is kept and the default
works.

Possible cover: R-CTAZT (`CONTRACT/voice-dictation.md`: "Accept up to 2,000 ASCII characters") and R-TQJ0F
(`crates/farhelm-proto/src/gui_api/CONTRACT.md`) specify the list. Neither gives a reason or says that the language
limit is accepted, and both would change with a fix.

It came from the whole-product user-experience review, by reading the source. Nothing was run.
