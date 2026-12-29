# Stop can end an older live shell omitted from the warning when a sibling tab is visible

Reviewed commit: 2c9f01ac89f8016e58154b4cb81546271c4780c2

## TLDR

Stop can warn about one open tab and kill two, including work in a previously used tab that temporarily vanished from
the list.

## Details

Review terminal-3/l6 at 2c9f01ac89f8016e58154b4cb81546271c4780c2

Static analysis at range end under crates/farhelm-supervisor/src/service/. core/host_tabs.rs:1763-1820 can turn an
unavailable tab whose socket disappeared into Gone while its recorded process still runs. Lines 216-224 omit it.
core/tests/host_terminals.rs:9440-9516 explicitly model the live missing socket and Stop beating automatic restoration.
With another visible tab the no-tabs guard at handlers.rs:866-885 and core.rs:16301-21 is skipped. core.rs:16386-96
includes the hidden tab. The new settlement at core/host_tabs.rs:1375-1421,1491-1509,1579 restores a live shell for
automatic cleanup but treats Stop as authorized to end the verified host directly. The parent already swept by marker
before settlement. This change adds direct ending and protects only zero-tab Stops. R-94YRK requires an accurate count
and R-MSEN9 binds consent to that warning. R-7KJS4 covers newly opened tabs before input, not older hidden work. Check
the zero-tab test with a visible sibling and a counted desktop confirmation. Restore or refuse unresolved hidden live
tabs before stopping anything for such requests, distinguishing unconditional Stop. Synthesis adds desktop evidence for
the counted warning. crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs:195-230 explicitly expects “Stop the
agent and close 1 terminal tab?” and sends false for the tab guard. This is distinct from blanket permission for all
tabs.

Suggested bucket: highest, loss of running work beyond a destructive warning. Confidence: likely, assumes Stop wins the
explicitly recognized interval before the reap restores the tab.

Possible coverage: Discovery cross-check rules out duplicate coverage. lifecycle-11/l4 concerns scrolling on an agent
approval card, whereas this path uses a fully visible, unchanged desktop warning. terminal-7/l4 concerns naming failures
after sending Stop. R-JGQCF specifies the zero guard, R-B6ZV0 ends all tabs after consent. Neither explicitly accepts
undercounting previously used tabs.

Discovery 3 cross-check: focus-2/l13 is a different trigger upstream. A header redraw between press and release can
change a zero-tab guard, whereas this case needs no redraw and starts with a positive count. Both reach the same
unguarded tab branch: session_list/stop.rs:107-113,393-404 sends explicit false for a nonempty snapshot even if
confirmations are skipped. crates/farhelm-helm/src/sessions.rs:3485-3498 and client.rs:3851-3861 preserve it. The HTTP
omission default at crates/farhelm-proto/src/lib.rs:4166-4172 does not apply. service/handlers.rs:1333-1336 closes the
tabs on success. Fixing the header press alone would leave the counted-warning case.
