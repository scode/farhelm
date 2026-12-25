---
kind: changed
---

**Custom** permission flags no longer accept `--append-system-prompt` for OMP, or `--no-daemon` and
`--dangerously-bypass-hook-trust` for Codex, because Farhelm passes them itself. For OMP, your own instructions used to
be dropped without a word, unless Farhelm's agent instructions or conversation tracking were turned off on the host. The
option is refused there too; put the instructions in the first message instead.

Sessions that already use such a flag still restart. **Clone**, **Replace with…**, **Restart with…**, templates and
recent setups that hold one are refused until you remove it.
