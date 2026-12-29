+++
summary = "Vendored, patched upstream trees (alacritty_terminal, vte, GPUI crates, gpui-agent) and their patch layers."
implements = ["terminal-core","desktop-chrome-and-ui"]
implements_rules = ["R-KXZG3","R-6VHWT","R-AM5N4","R-R6TZG","R-AMCX3","R-ZT4FW","R-4YZ96","R-5W6NH","R-7RPY1","R-G9KB0","R-1Q5TH","R-KR9GC","R-8E0C9","R-REG31","R-22S0V","R-Y35VV","R-93XYS","R-NXJE0","R-Z6HX9","R-PW8TS","R-RXA7R","R-6DGH0","R-Z8SP5","R-6V6DF","R-MMYJW","R-M5XPE"]
+++

# Vendored crates: what their consumers get

The patched upstream trees under `vendor/` (the terminal crates `alacritty_terminal` and `vte`, the GPUI crates and the
gpui-agent bridge) are consumed through the root `Cargo.toml`, which swaps the patched crates.io trees in with
`[patch.crates-io]`. What each patch changes is in `vendor/README.md`; the rules for changing the trees are in this
module's `INTERNALS.md`.

## Summary

No rules yet.
