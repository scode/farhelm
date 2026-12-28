### What this was about

Clicking Tunnel and open on an approval card could leave Delete selected underneath the warning. A second Enter after
dismissing the warning, after the request expired or after Allow finished saving could delete the session. The
maintainer chose the same protection for all three exits and for both keyboard and mouse entry.

### Things you should know

A card's dialog closing over a confirmation or menu now returns to the previous control only if it is still there and
safe. Otherwise focus goes to a safe choice such as Cancel. Focus skips Discard in Settings even though the button looks
neutral. If a control disappears during that first redraw, the same protection applies. Later, unrelated focus loss
still uses the usual nearest control.

Add host still refuses to open over another dialog. It can open over an interrupted session's inline Replace question.
Closing Add host there returns the keyboard to the session card and leaves Replace unanswered. You can still
deliberately select Delete and press Enter.

### Open questions and possible follow-ups

The shortcuts guide describes the usual Escape behavior. At the next docs refresh, mention that returning from a card
can select Cancel instead. Website documentation is outside this code plan. No product decision remains.

### PRs

- [#7131 — Return focus safely after approval card dialogs](https://github.com/scode/farhelm/pull/7131/changes)

### Checks run, reused and skipped

Recorded Linux development runs used `cargo nextest run --locked -p farhelm-gui --lib`. Two earlier launches ended
before returning test results or recorder IDs. Neither counted as evidence.

- The focused regression run on c6b8be25 passed 9 of 9 with
  `-E 'test(/a_card_dialog|a_card_warning|an_expiring_tunnel_warning|a_card_never_returns_to_a_danger_menu_item|a_card_skips_a_danger_item_outside_the_tab_order/)'`
  (1a9fe82c-e967-4863-bb87-babb9b54646f).
- After review, on a2729fe4,
  `-E 'test(/layers_tests::|focus_tests::|approvals::|prompt_tests::|hosts::|terminal::tunnels|components::tests::select|sign_in::/)'`
  passed 942 of 942 (d07ae078-f952-40b0-8576-651c92d7cf9d), including the real Add host and tunnel flows, keyboard
  activation, expiry, a delayed save and focus after redraw.
- On ec2b5866,
  `-E 'test(/terminal::attached::.*(warning|consent|tunnel)|settings::.*(discard|warning)|session_list::.*delet/)'`
  passed 219 of 219 (4c447180-55bf-4b04-a438-51e8e1fc5531) to check ordinary warnings and deliberate actions outside the
  card path.
- Formatting, diff, instruction, test-delay and changelog checks passed. The spec checker reported no errors and 369
  warnings. I reran the static checks after an interruption. The runs on a2729fe4 and ec2b5866 still apply to 85004aa9
  because only comments changed after review. I skipped screenshot comparisons because drawing is unchanged and
  unrelated workspace suites because only desktop focus behavior changed.

### Review outcome

Opus High found no blocking defects. I clarified the focus rules in the code and added coverage for clicking Add host
over Replace and for returning to a harmless link by keyboard while the card survives. The whole-plan spec review found
three stale comments at 2078e2cd. I corrected and verified them locally at 85004aa9. The spec checker and review scope
comparison found no new obligations. No in-app wording changed, so I skipped the wording review.
