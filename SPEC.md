# Farhelm specification

This file used to hold Farhelm's product specification, and `SPEC_impl.md` its implementation choices; both now live in
the module spec tree. The product spec is the root's CONTRACT, split into parts under `CONTRACT/` (`CONTRACT/global.md`
applies everywhere), and every module directory has a `CONTRACT.md` (what callers rely on) and an `INTERNALS.md` (rules
for changing it), with shared contracts under `SHARED/` and history under `spec-lore/`. Run
`python3 -B scripts/spec-for <paths>` to list the rules that apply to a change, and
`scripts/spec-for --old '<citation>'` to find where a citation of the old files went; the old files themselves are
frozen, byte for byte, in `spec-lore/frozen/`.
