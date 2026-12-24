# While a host's setup check waits for SSH sign-in, its menu opens with Remove highlighted

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Opening a host's actions menu normally highlights Retry. While that host's setup, update or uninstall check waits for a
sign-in answer, the highlight starts on the red Remove item instead. Pressing Enter then asks to forget the host, or
forgets it immediately when 'Remove hosts without asking' is on.

## Details

Bucket: `high`. Borderline `high`/`other`; the higher one is taken. With removal questions off, opening the menu and
pressing Enter forgets the host with its pins, groups, mutes and marks, although Remove is visibly highlighted and the
supervisor and sessions on the host stay. It would be `highest` if that per-host state counts as user-owned work.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-manage-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-RKE1Q allows Remove in this state but says nothing about where the menu starts. R-YNKQ8
starts confirmations on the confirming button, which does not cover a menu's start.

Location: `crates/gui/farhelm-gui/src/hosts/menu.rs:194`.

`crates/gui/farhelm-gui/src/hosts/offers.rs:651-678` (`current_menu_offers`) turns Remove back on when
`operations.rs:1015` `can_remove_during_setup_sign_in` holds, while `in_flight` keeps Retry, Settings and Uninstall
disabled and withholds Re-run and Update. `open_menu`'s walk (`menu.rs:194-219`) starts focus on the first command that
can act, which is then Remove, for a plain press of the toggle too. The comment above the walk says none of the
destructive commands is where Down starts while Settings cannot act; that is false of `current_menu_offers`. With the
preference on, `remove.rs` `start_shown` submits without a question. Forgetting an SSH host leaves its supervisor and
sessions running (R-NJ35R), but pins, group membership, seen stamps, mutes and marks start fresh on re-adding (R-JM5AR).

Tests: `settings_waits_for_the_hosts_own_work_in_flight` (`menu/tests.rs:350`) asserts that a busy host's menu starts on
Retry, and its comment says every item is unavailable while the host is busy, but it uses a plain save, not a sign-in.
`remove_starts_during_host_setup_sign_in_and_defers_ready_replay` (`hosts/setup/tests.rs:758`) reaches the sign-in
state, clicks Remove and never checks the starting focus. `offers/tests.rs` has no case for `current_menu_offers`. Fix:
exclude the sign-in exception from the starting walk and fall back to the first drawn command, with a starting-focus
assertion in the sign-in test.

Confidence: confirmed from source, not observed running.

Possible cover: R-RKE1Q allows Remove in this state but says nothing about where the menu starts. R-YNKQ8 starts
confirmations on the confirming button, which does not cover a menu's start.
