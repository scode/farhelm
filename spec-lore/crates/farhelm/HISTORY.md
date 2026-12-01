# History: crates/farhelm

Read before changing or removing a cited rule; nothing here is a current rule.

## Removed commands

- undated (R-01SVB, R-16YFG, R-6V7AK, R-8E43S, R-9ZXFW): `farhelm helm run` and `farhelm helm setup`, which ran a
  standalone helm and wrote systemd user units for it on a Linux machine, were removed, and the release mirror setting
  (`--release-base-url`, `FARHELM_RELEASE_BASE_URL`) went with them; the dated product decision is P0015; source:
  I0704.2.

## The internal namespace

- undated (R-HC5E9): an underscore prefix for internal commands (`_stdio`) was considered and rejected: it is not a
  recognized convention, while an explicit `internal` namespace is self-describing and gives future internal commands a
  home; source: I0714.2.

## The stdio idle limit

- undated (R-6E396): `--stdin-idle-limit-secs` shipped in the same release as Tensorlake host support, and new Podman
  environments carry a prepared helper, so every supported environment helper has the option; that is why passing it
  unconditionally on environment routes is safe; source: I0677.2.
