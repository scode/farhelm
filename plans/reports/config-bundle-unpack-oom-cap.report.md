## What this was about

Settings can export your configuration to a file and import it on another machine. Before anything is replaced, Farhelm
opens the file and shows what it holds. A small, maliciously crafted file could make the app allocate gigabytes of
memory at that point and crash, before any confirmation appeared. The size limits on the file's contents did not help:
the archive format allows extra records that describe the file after them (long names and similar), and the archive
library read those records into memory whole before Farhelm saw them.

Triage confirmed the problem and recorded it as a code fix without a question, because the rules already require these
limits. On the second planning page you agreed that Farhelm should refuse such records outright, and accepted that a
configuration file repacked with an ordinary archive tool can then be refused.

What the plan did:

- A configuration file with any such extra record is refused at the record, without reading its content.
- As a second limit, a file that would unpack to more than the largest valid export (about 128 MiB) is refused at that
  point, whatever it holds.

Both use messages the app already had. The first says "this configuration file holds something other than plain files",
the second "this is not a Farhelm configuration file".

## Things you should know

- **Repacked files can be refused.** If someone unpacks an exported file and packs it again with an ordinary archive
  tool, the result may contain these records, and Farhelm refuses it. Farhelm's own exports never contain them, so
  exported files import as before. The changelog draft says this.
- **The second limit is a backstop.** With such records refused and each of the two files inside already limited, no
  file we know of can reach it. It is tested on its own, but no test would notice if the import stopped using it. I left
  that gap because the earlier checks refuse every file I could construct before it reaches this limit.

## Open questions and possible follow-ups

- The written rule does not yet say outright that a repacked file can be refused. I left this out because the queued
  plan `config-bundle-snapshot-cap-invariants` already carries that wording. If that plan is dropped, the wording still
  needs a home.

## The PRs

- [#5969](https://github.com/scode/farhelm/pull/5969/changes): limits what an imported configuration file can unpack to.

## Checks

Run:

- All 38 configuration file tests in the helm, which include exporting and importing again: all pass (run
  `c02d62e4-c95c-40d5-8f83-e1547a064862`). Only a test comment and the PR number in the triage record changed after it.
- The tests of the new behavior with the refusal of extra records switched off: the two that open a crafted file fail,
  as they should, and the separate test of the second limit still passes (run `60549996-e4dc-4c64-9c96-5cd0e0086126`).
- Clippy for the helm, formatting, the test delay check, the changelog format check and the spec tree check: all pass.

Skipped: the rest of the test suite, because the change is confined to unpacking a configuration file.

## Review outcome

- **Code review** (Opus, high effort): nothing that had to change. Its four optional suggestions, about one small
  safeguard and wording, were applied.
- **Spec review:** reviewed clean, in two complete parts, then one test comment was corrected locally. No rule text
  changed. The rule on opening configuration files now cites the two new tests.
- **In-app wording review:** skipped, because no user-visible in-app text changed.
