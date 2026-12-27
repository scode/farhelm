# Closed recovery note says file-only prompts came back with files that were never restored

Reviewed commit: 13532e25a4943900a29df935682896f47726cf39

## TLDR

After an agent closes, the only warning for two file-only messages can say “2 prompts came back with no text, only 2
files.” Neither file came back.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `clear-2/l9` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:1017`.

Under crates/gui/farhelm-gui/src/direct_agent/, tests.rs:2212-2214 describes the reachable mixed return path. A refusal
and a cut-off send beside a draft can both be file-only. A held text prompt then taken back into the cleared editor
inherits both counts via view.rs:5510-5515,1613-1625,1518-1529. On closure after that draw with no more sends,
:3634-3653 and :2100-2103 leave Others. At :9337,974-979,1007-1019 mixed reasons select ‘came back with’ and closure
removes the only reattachment instruction. Neither :4909 nor :9061-9079 can supply these files.
CONTRACT.md:164-170,215-218 R-A70GF requires the standalone note to say how many files did not come back. Only a quoted
note has an exception. State that these prompts had only files and that the files were not restored. Compare
tests.rs:9805-9833 which covers mixed reasons with no text only while open and the closed case only with some text.

Suggested bucket: other, misleading recovery status without deletion of host files.

Confidence: confirmed by source, no execution.

Possible cover: none.

Proposed drop: none. Additional validation: tests.rs:2320-2355 checks the actual combination of a refusal, cutoff and
later retraction, with text. view.rs:4187-4193,4213-4226 assigns independent IDs even to equal blank texts and clears
submitted chips. :4321-4339 retracts by queue ID without resetting this note. The same closed branch for a single reason
says only what files the messages had, also omitting what was not restored. Cover both closed variants together.
