# A non-directory supervisor home still qualifies its parents for home-folder tool selection

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

With inconsistent home settings, Farhelm can mistake a project for a parent of the user's home and select the wrong
installed tools.

## Details

Under crates/farhelm-supervisor/src, service/core.rs:7402–06 accepts a nonempty HOME, service/core/direct_agents.rs:2220
passes it to direct_agent/claude/probe.rs:35–36 which requires absolute UTF-8 only. In
direct_agent/claude-v3.mjs:252–270 the directory check applies to the wrapped HOME. At 297–303 the separate supervisor
path need only resolve, which a regular file can do. If the wrapper supplies a usable HOME, lines 182–184,313–322
consequently classify the file's parent as a home ancestor. R-A6JEC in direct_agent/CONTRACT.md:2126–31 says without a
usable home every folder counts as an ordinary project. Check that the resolved supervisor path names a directory before
returning either spelling, otherwise use the existing unknown-home fallback.

Suggested bucket: other, misconfigured supervisor home combined with a different valid wrapper home. Confidence:
confirmed by source for that configuration, no observed installation.

Possible cover: none

Introduced in bf578d5cb0f279a3e3246d4529e4fd465cf1b2c1, carried into f0acfd7bd74f65c141370fef691a5c2c45a4d585

Trailing review claude/l6.
