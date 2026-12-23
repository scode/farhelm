# With confirmations skipped, bulk Restart/Replace closes open terminal tabs without asking

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

With Skip session confirmations on, deleting a session that has open terminal tabs still asks first. Using
Restart/Replace on marked sessions does not: it closes those tabs, and whatever runs in them, on one click.

## Details

Bucket: `highest`. Programs running in open tabs are ended unasked. What would move it down: the user turned on Skip
session confirmations, its help names Replace, and the request carries what the drawn row showed. Older than the
reviewed range, and outside the scope of the approved plan `bulk-delete-open-tabs-confirm`, whose report calls it
unchanged. The reviewer set it aside as specified. An independent check disagreed: `R-HEN3Y` says such a row is sent and
`R-CR7XB` lists Replace among what is skipped, but neither says the loss is accepted or why, and `R-HEN3Y`'s reason
explains leaving rows out, not closing tabs. Only the commissioner's entry makes this a finding; the reviewer's record
below is still worded as a candidate. This may well be a deliberate choice that needs only its reason written down. If
not, always ask when a row to be replaced has an open tab, as `R-PAD9D` does for Delete. Check a single row's Replace
too, which `R-CR7XB` also lists.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `gui-consent/c6`

[could be highest] With confirmations skipped, the marked bar's Restart/Replace still closes open terminal tabs unasked,
unlike bulk Delete after #6027: specified by R-HEN3Y and not changed in this range's group

Location: `crates/gui/farhelm-gui/src/session_list/bulk.rs:488` (findings log line 13).

How::of returns Replace with the drawn row's own guard whenever confirmations are skipped, so a session with open tabs
is replaced and its tabs closed on one click. ebb1d0cf56eba1f371fd664c3f190835526d8d83 made every Delete of such a
session ask, but left Replace alone. Set aside for two reasons. First, the behaviour is specified:
CONTRACT/session-list.md, R-HEN3Y detail: 'With Skip session confirmations on, such a row is sent', where 'such a row'
includes 'an open terminal tab'; R-CR7XB (CONTRACT/destructive-consent.md) also lists row Replace and the marked bar's
Replace among what the switch skips, and R-PAD9D's always-ask rule is about Delete only. Second, no commit in this group
introduced or touched it, so it is outside the scope of findings. The request is still guarded by what the row showed.
Neither rule gives a reason for treating Replace differently from Delete; that is a product question for the maintainer,
not a defect of #6027.
