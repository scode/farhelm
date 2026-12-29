# Switcher ties can leave a visible matching folder unmarked, contrary to the displayed-value rule

Reviewed commit: 2fa833d05b269a4dc508e61e0a64d06a66f93d6a

## TLDR

Searching for a folder with the same name as the account can show the matching folder without highlighting any letters.

## Details

Review launch-1/l4 at 2fa833d05b269a4dc508e61e0a64d06a66f93d6a

The change introduced the tie rule for the new two-spelling search, preserving an older display behavior.
CONTRACT/desktop-chrome-and-ui.md:140–141,655–659 requires marking each matching displayed value at its first word
start. crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:351–362 uses the displayed spelling only when strictly
better and discards hidden offsets otherwise. The existing test session_list/quick_switcher/tests.rs:320–324 expects
zero marks for acct in ~/src/acct because the full /home/acct/src/acct matches first within the hidden home. The shown
spelling now independently earns the same tier (quick_switcher.rs:410,1861–1862). Prefer the visible spelling on ties,
update that assertion, or clarify the contract if the full-path tie preference is intentional.

Suggested bucket: other, visual feedback only. Confidence: confirmed by source and test expectation.

Possible coverage: R-KBCWJ cites that test but does not specify this exception.
