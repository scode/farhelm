# spec-for Check 17 strip_cfg_test mishandles struct-pattern match arms, `<` operators, and nested `#![cfg(test)]`

Reviewed commit: 623d11afc32a50e287478875e3e9813c9261ed84

## TLDR

The new Rust dependency checker in `scripts/spec-for` (Check 17) can both emit false undeclared-dependency warnings on
test-only code and silently skip scanning shipped code when stripping `#[cfg(test)]` items.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### spec-for Check 17 strip_cfg_test mishandles struct-pattern match arms, `<` operators, and nested `#![cfg(test)]`

Reviewer record `maintainer-tooling-and-spec-for/f1` (finding, log line 1); location: `scripts/spec-for:4642-4695`.

Reviewed commit: 623d11afc32a50e287478875e3e9813c9261ed84 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: The new Rust dependency checker in `scripts/spec-for` (Check 17) can both emit false
undeclared-dependency warnings on test-only code and silently skip scanning shipped code when stripping `#[cfg(test)]`
items. Details: In `scripts/spec-for` at `eb65f30ac97ace103892d916d4adaabb1ef9858b` (`_item_end` lines 4642-4665 and
`strip_cfg_test` lines 4668-4694), `strip_cfg_test` claims to skip any test-only item including match arms, constants,
functions, and test-only files, but has three concrete parsing defects (verified by source analysis):

1. Struct-pattern match arms stop before the arm body: `_item_end` returns immediately after the first balanced `{...}`
   at depth 0 (lines 4655-4657). For a `#[cfg(test)]` match arm whose pattern uses `{ ... }` — which already occurs five
   times in shipped repo code at
   `crates/farhelm-supervisor/src/scope.rs:503-504, 873-880, 998-1005, 1074-1080, 1216-1222`
   (`#[cfg(test)] Mode::Fake { ... } => { ... }`) — `_item_end` stops at the closing `}` of the pattern and leaves the
   entire `=> { ... }` arm body unstripped, so any module path inside that test-only arm is scanned as shipped code. The
   same early stop affects `#[cfg(test)] if cond { ... } else { ... }` or a `#[cfg(test)]` `const`/`static` initializer
   with a `{ ... }` block followed by more tokens before `;`.
2. Unmatched `<` in expressions swallows shipped code: `_item_end` increments `depth` for every `<` (lines 4660-4661) as
   if `<` always opens a generic parameter list. In a `#[cfg(test)]` constant, static, statement, or match guard
   containing `<`, `<=`, or `<<` (for example `#[cfg(test)] const MASK: u32 = 1 << 4;` or
   `#[cfg(test)] n if n < 5 => ...`), `depth` stays non-zero past the terminating `;`, `,`, or `{`, so `_item_end`
   silently eats subsequent shipped items until enough stray `>` characters happen to reduce `depth` to 0 (or to EOF),
   hiding real undeclared dependencies.
3. Inner `#![cfg(test)]` inside a nested block skips the whole file: `strip_cfg_test` lines 4688-4689 return `None`
   whenever `match.group(1)` (`!`) is non-empty, without checking whether the inner attribute sits at top level (brace
   depth 0) or inside an inline `mod tests { #![cfg(test)] ... }` block. A file containing an inline `mod` with
   `#![cfg(test)]` would have its entire shipped code skipped.

How to verify: Trace `_item_end` on `crates/farhelm-supervisor/src/scope.rs:873-890`, on
`#[cfg(test)] const X: bool = 1 < 2; use gui::Real;`, and on `mod tests { #![cfg(test)] use gui::T; } use gui::Real;`,
or add unit cases to `UndeclaredDependencyTest` in `scripts/test-spec-for.py`.

Fix: (1) In `_item_end`, after consuming a balanced `{...}`, check whether the next non-whitespace token is `=>`
(struct/block pattern in a match arm) or `else` (if/else chain) and continue scanning the arm/branch body, and for
`const`/`static`/`let` continue to `;` outside braces; (2) do not treat `<` after `=` (value initializer) or `if`
(guard) as a generic opener, or track `<>` separately from `()`/`[]` so `;` at `paren_depth == 0` still ends an item;
(3) track brace depth before returning `None` for `#![cfg(...)]`, and inside a `{...}` block strip only the enclosing
block instead of the whole file.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `maintainer-tooling-and-spec-for/f1` (finding), group `maintainer-tooling-and-spec-for`, findings log line 1
