# Spec text: six spec citations still point to hosts/{CONTRACT,INTERNALS}.md for rules moved to hosts/terminal

Reviewed commit: 9341d19e04200aec635069311525e008c6272875

## TLDR

No runtime bug, but six prose cross-references in the spec tree still point to `hosts/CONTRACT.md` or
`hosts/INTERNALS.md` for rules that moved to `hosts/terminal`.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Six spec citations still point to hosts/CONTRACT.md or hosts/INTERNALS.md for rules moved to hosts/terminal in #5461

Reviewer record `spec-mod-core/l2` (finding, log line 8); location:
`crates/farhelm-supervisor/src/hosts/terminal/INTERNALS.md:99`.

Closing lead l2 as a confirmed finding after grepping CONTRACT/, SHARED/, crates/, and INTERNALS.md.

Reviewed commit: 9341d19e04200aec635069311525e008c6272875 Suggested bucket: other (stale internal spec cross-reference
paths after moving rules; rule IDs remain unique and resolvable via `scripts/spec-for expand`, so impact is reader/agent
misdirection only) Confidence: confirmed proposed_drop: none possible_cover: none Caveats: `scripts/spec-for check` does
not validate file-path prose alongside `R-XXXXX` citations, so these stale paths passed automated checks silently. TLDR:
Moving rules from `hosts/` to `hosts/terminal/` left six spec references pointing to the old `hosts/` files instead of
`hosts/terminal/`, misdirecting anyone following the file paths. Details: Commit
9341d19e04200aec635069311525e008c6272875 moved `R-KQHJK` from `crates/farhelm-supervisor/src/hosts/CONTRACT.md` to
`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md` and `R-4TBST` from
`crates/farhelm-supervisor/src/hosts/INTERNALS.md` to `crates/farhelm-supervisor/src/hosts/terminal/INTERNALS.md`, but
left six explicit file-path citations pointing at the old files:

- `crates/farhelm-supervisor/src/hosts/terminal/INTERNALS.md:99` (`R-4TBST`):
  ``(`crates/farhelm-supervisor/src/hosts/CONTRACT.md`, R-KQHJK;``
- `CONTRACT/process-cleanup.md:209`: ``(`crates/farhelm-supervisor/src/hosts/CONTRACT.md`, R-KQHJK)``
- `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md:79`:
  ``(`crates/farhelm-supervisor/src/hosts/CONTRACT.md`, R-KQHJK)``
- `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md:264`:
  ``(`crates/farhelm-supervisor/src/hosts/CONTRACT.md`, R-KQHJK)``
- `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md:321`:
  ``(`crates/farhelm-supervisor/src/hosts/CONTRACT.md`, R-KQHJK)``
- `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md:98-99` (`R-E9QT5`):
  ``(`crates/farhelm-supervisor/src/hosts/INTERNALS.md`, R-4TBST)``

(Additionally, `crates/agent-host/CONTRACT.md:187-188` refers readers to
`crates/farhelm-supervisor/src/hosts/CONTRACT.md` for how the supervisor verifies/signals a child; verified signalling
stays in `hosts/CONTRACT.md` while child pinning `R-KQHJK` moved to `hosts/terminal/CONTRACT.md`.)

How to verify: Run `git grep -n 'hosts/CONTRACT.md\|hosts/INTERNALS.md' -- CONTRACT/ SHARED/ crates/` and compare the
cited rule IDs against `hosts/terminal/CONTRACT.md` and `hosts/terminal/INTERNALS.md`.

Fix: Update the six citations above to point to `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md` (for
`R-KQHJK`) and `crates/farhelm-supervisor/src/hosts/terminal/INTERNALS.md` (for `R-4TBST`).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-core/l2` (finding), group `spec-mod-core`, findings log line 8
