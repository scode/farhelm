# A correct email, date or web address with a space at the end is refused

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks for an email address. The user copies one from a page or a mail, with the space after it, pastes it and
presses Enter. The form answers `Enter an email address`, while a correct address is on screen. The space can't be seen,
so the user has no idea what to change. A pasted number with a space around it is accepted.

## Details

The checks for formats in `crates/farhelm-proto/src/direct_agent/question.rs:816-932` (`is_date`, `is_date_time`,
`is_email`, `is_uri`) judge the text as typed and allow no space at either end. `Form::value` in
`crates/gui/farhelm-gui/src/direct_agent/question.rs:389-390` passes typed text on unchanged. Only `parse_number` trims
(625-634), with the comment that spaces around a pasted number are not part of it.

A fix would trim the text of a field with a format in `Form::value`, so that the check, the review and what is sent
agree. The shared check and the protocol then stay as they are, and free text without a format stays as typed. A test
with `ada@example.com ` in an email field shows it.

Confidence: confirmed from source. Unverified premise: that an agent in use asks for such a format. The recorded
Antigravity questions have plain text only, but R-FW5K0 lists the formats as supported.

Suggested bucket: `other`. No rule was found that covers it.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
