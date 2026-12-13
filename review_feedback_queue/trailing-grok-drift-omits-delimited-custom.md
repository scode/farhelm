# permission_modes drift test omits GrokBuild from delimited_custom

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a

## TLDR

Test gap: the live permission-mode drift test leaves Grok Build 2.x out of the trailing-`--` Custom-flags case even
though launch compilation now treats Grok Build 2.x like Antigravity for `--` handling (unverified whether the live
`grok` CLI accepts a bare trailing `--` with no operand).

## Details

Bucket: `other`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### permission_modes drift test omits GrokBuild from delimited_custom despite R-EC7RJ and R-72T7N adding -- delimiter handling for Grok Build 2.x

Reviewer record `grok-tests/l1` (finding, log line 8); location:
`crates/farhelm/tests/e2e/real_agent_capture/drift/permission_modes.rs:195`.

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a Suggested bucket: other Confidence: likely (unverified
premise: whether the live Grok Build 2.x CLI accepts a trailing bare `--` with no following positional operand, as
Antigravity's delimited_custom case passes; no test, doc, or spec in the repository settles that live CLI behavior,
though `spec-lore/crates/farhelm-helm/src/launches/HISTORY.md:41-42` explicitly cites "A Custom field ending in `--`")
Proposed drop: none Possible cover: none TLDR: The live permission-mode drift test does not check custom permission
flags ending in `--` for Grok Build 2.x, even though Grok Build 2.x now has special `--` handling in launch compilation
so Restart keeps its resume selector before `--`. Details: In commit 65877eaec99edf83a8de31c8ac5019985cb8293a,
`crates/farhelm-helm/src/launches.rs:976-984` (`custom_positional_tail_len`) added `LaunchHarness::GrokBuild` alongside
`LaunchHarness::Antigravity` to keep `--` and any following operands after the conversation selector (`--resume <id>`),
matching R-EC7RJ (`crates/farhelm-proto/src/launch/CONTRACT.md:113`: "For Antigravity (TUI) and Grok Build 2.x, a bare
`--` and any following words come after those options.") and R-72T7N
(`crates/farhelm-helm/src/launches/INTERNALS.md:314-322`; `spec-lore/crates/farhelm-helm/src/launches/HISTORY.md:41-42`:
"the `grok-build` plan extended Antigravity (TUI)'s end-of-options handling to Grok Build 2.x. A Custom field ending in
`--` could otherwise turn the conversation selector into prompt text.").

However, in `crates/farhelm/tests/e2e/real_agent_capture/drift/permission_modes.rs:193-205`, `delimited_custom`
(documented as "The harnesses whose CLI ends its options at `--` get a second Custom launch that ends in one") placed
`GrokBuild` in the `None` arm alongside `Grok`, without either adding a `DelimitedCustom` entry
(`words: &["--permission-mode", "default", "--"]`, `selector: "--resume"`) or documenting why `GrokBuild` cannot run
that live check (for instance if `grok` rejects a trailing bare `--` without a positional prompt).

How to verify: Compare `crates/farhelm-helm/src/launches.rs:976-984`, `R-EC7RJ`, and `R-72T7N` against
`crates/farhelm/tests/e2e/real_agent_capture/drift/permission_modes.rs:195-204`, and check live whether
`grok --no-leader --permission-mode default --` starts the composer. What a fix looks like: If Grok Build 2.x accepts a
trailing bare `--`, add a `GrokBuild` arm to `delimited_custom` in `permission_modes.rs:195` (with
`selector: "--resume"`) and extend the unit test at `permission_modes.rs:447`; if `grok` rejects a bare trailing `--`
with no operand, document that explicitly in `delimited_custom` so future readers know the omission is deliberate.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `grok-tests/l1` (finding), group `grok-tests`, findings log line 8
