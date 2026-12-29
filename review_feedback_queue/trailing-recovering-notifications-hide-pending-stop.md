# Recovering Notifications can hide a pending Stop by replaying an old failure

Reviewed commit: 921dafaf5322a482e1b9afc969d0e3c0d5065d58

## TLDR

If Notifications cannot load when the window opens, an old failure can make a new Stop look finished while the host is
still working.

## Details

Review messages-12/l7 at 921dafaf5322a482e1b9afc969d0e3c0d5065d58

crates/farhelm-helm/src/notices.rs:325-353,865-873,895 reads persistent history independently.
ui_channel.rs:775-783,504-516,884-922 starts a failed collection with an empty order while other collections remain
usable. Under crates/gui/farhelm-gui/src/, session_list/stop.rs:342 and operations.rs:1079-1095 allow Stop with no
notice baseline and use zero. When the first successful read restores a matching historical problem, its positive ID
passes session_list/outcome.rs:148-159, even if it was already resolved. The channel flushes reads before the timeout
reply at ui_channel.rs:1235-1251. Compare session_list/lifecycle_tests.rs:1398-1449 with the old notice first visible at
that flush instead of at dispatch. A previously completed failure is not the overlapping action allowed by R-FYHV7.
Distinguish an unknown baseline from a known empty one. Supply a reliable notice watermark at dispatch or conservatively
seed unknown history on recovery and document the ambiguity.

Suggested bucket: other, rare false status. Confidence: confirmed from static control flow for an initially unavailable
Notices collection recovering after dispatch. No runtime observation.

Possible coverage: R-0AM7N requires a newer late problem. R-YAEY1 retains previous entries only if already delivered.
