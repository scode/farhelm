# Mac loopback spec summaries omit detail obligations and R-99F5K is stale

Reviewed commit: 79bd3983295bd7bd63dd59cb602738e6d1a26f6f

## TLDR

Spec text: the summaries for Mac loopback click refusals (`R-47Y29` and `R-SZ05K`) omit obligations stated in their
details (unchanged at release, required host-and-port display), and the direct-agent link rule (`R-99F5K`) was not
updated for unknown-destination refusals or parsed-URL clicks.

## Details

Bucket: `other`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Spec summary-vs-detail omissions and stale R-99F5K after Mac loopback destination and printed-URL changes

Reviewer record `link-tunnel/f7` (finding, log line 7); location: `CONTRACT/open-url-and-tunnels.md:58`.

Reviewed commit: 79bd3983295bd7bd63dd59cb602738e6d1a26f6f Suggested bucket: other Confidence: confirmed Proposed drop:
none Possible cover: none

TLDR: The specification edits for Mac loopback click refusals leave obligations hidden in detail sections rather than
their summary lines, and leave the direct-agent surface's tunnel rule out of date with the new unknown-destination
refusal and parsed-serialization click behavior.

Details: Checked per `.agents/spec-compliance-review.md` ("Spec edits" and "Verdicts" / rule defects):

1. `CONTRACT/open-url-and-tunnels.md:58-60` vs `:250-258` (`R-47Y29`, commit `79bd398329`):
   - Summary line:
     `In the Mac app, until Farhelm knows whether a session runs on this Mac, a click or Cmd-click on a loopback link (R-RN9SB) in its terminal or directly integrated agent's transcript is refused with an explanation; in a remote session either click also needs the host-and-port hover on screen at mouse down.`
   - Detail adds two obligations/qualifications missing from the summary: (a) `and unchanged at release` (line 257 — a
     reader following only the summary would not know a destination/host change between mouse down and release must be
     refused), and (b) `eligible loopback links ... (module mechanics in R-SZ05K)`, where `R-SZ05K` narrows coverage to
     links "that meet the tunnel URL length limit and other URL checks" (see `f5` for the underlying security issue with
     non-strict OSC 8 loopback URIs).
2. `crates/gui/farhelm-gui/src/terminal/CONTRACT.md:80` vs `:234-243` (`R-SZ05K`, commit `7a7add6c09`):
   - Summary line: `Refuse and explain Mac loopback clicks on unknown or changed destinations (detail).`
   - Detail adds an obligation not named in the summary:
     `For a remote session the display must already show the host and port (R-EAST9)` (line 241), and neither summary
     nor detail mentions commit `97a1280764`'s presentation wait (`prompt::when_shown`).
3. `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:72-76` and `:206-218` (`R-99F5K`, stale after `7a7add6c09` and
   `06b9eff970`):
   - `R-99F5K` was not updated when `7a7add6c09` added unknown-destination and changed-destination refusals or when
     `06b9eff970` changed non-tunnel clicks to open the parsed serialization (`web_target`). Both summary
     (`Local sessions and other platforms get no such hover or tunnel`) and detail
     (`any other click opens it as printed, on this Mac`) omit the pre-read refusal on loopback addresses (which applies
     even when the session turns out to be local, per `R-47Y29` / `R-SZ05K`), omit changed-destination invalidation, and
     contradict `R-NFHM0` (`direct_agent/INTERNALS.md:471`:
     `Other clicks open the parsed serialization (R-MFT3Y) through the app's browser opener`).

- How to verify: Compare the quoted summary and detail lines in `CONTRACT/open-url-and-tunnels.md`,
  `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`, and `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` against
  `crates/gui/farhelm-gui/src/direct_agent/links.rs:785-808` and
  `crates/gui/farhelm-gui/src/terminal/disclosure.rs:196-212`.
- Fix: Update `R-47Y29` summary to include "unchanged at release" (and align its eligibility scope after resolving
  `f5`), update `R-SZ05K` summary to name the required host-and-port display (and presentation wait), and reconcile
  `R-99F5K` with `R-47Y29`, `R-SZ05K`, and `R-NFHM0`.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `link-tunnel/f7` (finding), group `link-tunnel`, findings log line 7
