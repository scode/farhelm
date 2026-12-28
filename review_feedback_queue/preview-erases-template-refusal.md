# A failed checkout preview erases a newer template refusal before the next edit or Launch press

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If a shortcut fails while a guarded launch waits for its folder, the folder error can erase the explanation for why the
shortcut did nothing.

## Details

### Source from `launch-confirm/l17`

Change under review: 9c8212dcb5442a7f4367c3cfc5e03bec099f6a97

Location: `crates/gui/farhelm-gui/src/launcher/view/checkout.rs:527-548`

Source only. The reverse order from the initial lead has a specific lifetime requirement. In crates/gui/farhelm-gui/src,
templates/CONTRACT.md:253-258 R-QR5S8 requires a refused batch to stay until another edit or Launch press.
templates/dispatch.rs:139-149 and launcher/view.rs:1400-1403 put the shortcut refusal in note without editing or ending
the wait. launcher/checkout_tests.rs:2621-2638 establishes this state but presses Launch again. Without that press, a
failed or superseded preview calls wake_refused at launcher/view/checkout.rs:527-548. launcher/view.rs:3761-3764
overwrites note with WakeRefusal. launcher/view/search.rs:867-879 now draws no shortcut error. The automatic result of
the earlier press is neither a new press nor an edit. Keep the checkout alert separate from command notices. Verify that
both remain after a failed preview, then clear on an edit or a new press.

Suggested bucket: other, a timing-dependent lost explanation. Confidence: confirmed.

Possible cover: CONTRACT/checkouts.md:569-577 R-QHP63 requires a launch alert but does not displace the command-field
message. No independent duration claim for the opposite ordering.

Proposed drop: none
