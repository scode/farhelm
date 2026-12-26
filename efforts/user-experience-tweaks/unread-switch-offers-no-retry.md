# A Settings switch whose value could not be loaded stays dead with no Retry

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Some Settings switches must first load their value. If that load fails once, the switch is grayed out for the rest of
the visit. The line under it says "Could not load or save", so the user cannot tell whether a choice of theirs was lost,
and it offers nothing to press. Going to another page and back does not help. Only closing and reopening Settings does,
and the user has to guess that.

## Details

`crates/gui/farhelm-gui/src/settings.rs:1176-1199` sets `read_started` for the trust and hook switches before the read
answers and never clears it on failure. The ready checkout switch is read only when `checkout_fields` is first made
(`crates/gui/farhelm-gui/src/settings.rs:1159-1174`). Only an imported configuration resets these
(`crates/gui/farhelm-gui/src/settings.rs:2047-2066`). A failed read becomes `Known::Unreadable`, which makes the switch
unavailable (`crates/gui/farhelm-gui/src/settings/configured.rs:100-125`).

`configured::failure` (`crates/gui/farhelm-gui/src/settings/configured.rs:190-205`) draws one line with one prefix for a
failed read and for a refused save. The prefixes are in `crates/gui/farhelm-gui/src/settings/agent_trust.rs:478`,
`crates/gui/farhelm-gui/src/settings/hook_settings.rs:58` and `crates/gui/farhelm-gui/src/settings/checkouts.rs:100`.

The comment on `retry_loading` (`crates/gui/farhelm-gui/src/settings/choices.rs:636-639`) says that every Settings form
whose read can fail offers a retry. The two checkout fields on the same page as the ready checkout switch do.

A fix draws that Retry beside an unreadable switch, or reads again when its page is shown, and words a failed load and a
refused save differently. The test `a_failed_trust_read_leaves_the_switch_unavailable_with_its_reason` in
`crates/gui/farhelm-gui/src/settings/tests.rs` pins today's state.

Confidence: confirmed from source.

Suggested bucket: `other`. The read goes to the local helm and rarely fails, and reopening Settings recovers.

Possible cover: `R-FPC4P` and `R-7X2TV` require that an unread switch is unavailable and not shown as off. Neither says
that a missing retry is accepted.

This came from the whole-product user-experience review. It was read in source, not run.
