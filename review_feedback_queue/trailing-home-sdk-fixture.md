# Home-folder tests cannot distinguish rejecting a local SDK from failing to find it

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

The home-folder tests would still pass if the adapter started accepting an SDK from the home folder’s own node_modules.

## Details

Under crates/farhelm-supervisor/src/direct_agent, claude-v3.test.mjs:191–198 creates the fake package only at the global
path. Lines 211–219 put executables alone in the local node_modules. Lines 239–240 pass that directory as the npm root
and check reason sdk. In claude-v3.mjs:153–166,313–323, a missing package.json at that path gives the same sdk refusal
even if the local-root check is removed. claude-v2.test.mjs:181–187,200–209,229 has the same setup. The scope matters
here. claude-v1.test.mjs:498–500,516,527–529 distinguishes import for an ordinary project. That test does not exercise
the home exception. Supply a loadable fake package in both locations and verify its loadability independently or give
its import a distinct observable outcome. Keep the PATH decoys, which exercise a different check.

Suggested bucket: other, false-positive fixture only. Confidence: confirmed from source.

Possible cover: none

Introduced in bf578d5cb0f279a3e3246d4529e4fd465cf1b2c1, copied into f0acfd7bd74f65c141370fef691a5c2c45a4d585

Trailing review claude/f3.
