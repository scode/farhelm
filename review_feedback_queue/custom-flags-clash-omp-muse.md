# Some OMP and Muse custom flags clash with Farhelm's hidden ones and the session fails to start

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The launcher's Custom permission flags let a user pass their agent's own options. For OMP, `--trusted-extension` cannot
be combined with an option that Farhelm adds behind the scenes. For Muse, a hooks setting clashes with the one Farhelm
adds. In both cases the launcher accepts the flags, and the session then ends at once with the agent complaining about a
combination, half of which the user never wrote. For other agents Farhelm refuses such flags before launch and explains
why.

## Details

Bucket: `other`. The failure is immediate, few users pass these flags, and removing the flag gets them going.

OMP: Farhelm passes its reporting extension with `-e` (`crates/farhelm-supervisor/src/agent_kind/mod.rs:899-930`). The
comment at `agent_kind/omp.rs:263-266` says that OMP refuses to combine `--trusted-extension` with it, "so appending
Farhelm's extension would turn a valid launch into an error before the session starts".

Muse: Farhelm passes its hooks as configuration (`agent_kind/muse.rs:20-60`), and the comment at 63-65 says "Muse
rejects clashing config keys".

Both files have a guard that leaves Farhelm's flags out when the user's clash, but it is used only for sessions saved by
old versions; the Muse comment says so. The helm's check of Custom flags, `validate_custom_options`
(`crates/farhelm-helm/src/launches.rs:782-850`), refuses clashing flags for Codex and some others and has no case for
these two flags.

Verify: start OMP with Custom flags `--trusted-extension` and a path, and Muse with a hooks override, and read the pane.

Fix: refuse both in `validate_custom_options` with a sentence that names the flag and says that Farhelm uses the other
half itself, as is done for Codex's `--profile`.

Possible cover: R-QTED7 has Farhelm refuse flags it passes itself. These flags are not the same as Farhelm's but cannot
stand beside them, so the rule neither covers nor accepts this. R-ESR6G accepts such clashes in commands the user
writes, not in Custom flags. Two findings of the same kind are settled: triage outcomes
`omp-custom-system-prompt-overridden.md` (OMP's `--append-system-prompt`) and
`codex-custom-flags-repeat-farhelm-flags.md`.

Confidence: confirmed from source that the flags are accepted and combined. That the agents refuse the combination is
the repository's statement and was not observed.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
