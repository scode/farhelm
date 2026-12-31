# History: crates/gui/farhelm-grid-model

Read before changing or removing a cited rule; nothing here is a current rule.

## Ported from the old web client

- undated (R-NGDBY): printed file-path recognition (`paths.rs`) was ported from the old browser app's terminal-files.js
  at the reference commit; source: I0366.1
- undated (R-1A6GH): the 8192-unit bound counts UTF-16 units, the old client's measure, kept so the same output reaches
  the same limit; source: I0366.3
- undated (R-XZPGE): the old client also joined rows a program filled and ended with CR LF; the recorded oracle of its
  answers now guards only the safety direction; source: I0371.3, I0371.7

## Decisions

- 2026-12-22 (R-458GX): `loopback_port` was split out of `tunnel_port`. The terminal had taken "no tunnel" to mean "not
  loopback", which let links the helm would refuse to tunnel open on the wrong machine; source: the maintainer's triage
  decision on outcome `trailing-non-strict-loopback-uri-bypasses-mac-refusal.md`.
- 2026-12-30 (R-PDQXS) The maintainer chose terminal word separators for double-click in a direct-agent transcript
  (`transcript-text-selection`). Sharing the set keeps words like `feature-sized` together in both places. A click on
  punctuation or a space still has its own meaning in a terminal.
