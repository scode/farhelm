# Frozen copies of the old root specs

NOTE: These are historical records, not rules. Nothing here is authoritative; the module spec tree is (start with
`scripts/spec-for <paths>`).

`SPEC.md` (product behavior) and `SPEC_impl.md` (implementation) were the repository's two root specs until the
cutover to the module spec tree. The copies here are byte-identical to the files at revision 4a6a5753, the revision
the migration froze them at, and are never edited (dprint skips this directory).

Every unit of both files was split into obligations, and each obligation got exactly one disposition in the new tree:
a rule (by ID, in a module CONTRACT or INTERNALS, a product part under `CONTRACT/`, or a shared contract), a history
entry under `spec-lore/`, an enforcement mapping, a placement in a module manifest, a place in a spec file's opening
prose, or a code pointer for mechanism the code docs already state. A few obligations (cross-references to another
unit's rule, list lead-ins, notes about the old documents themselves) kept nothing, and the ledger says why. The ledger
in `spec-lore/ledger/` records all of it. To find where an old citation went, run
`python3 -B scripts/spec-for --old '<citation>'`: it takes a heading path (`SPEC_impl.md, "GUI architecture"`), a
quoted sentence fragment, a line reference (`SPEC.md:4108`), or a unit or obligation ID (`P0379`, `I0138.4`).
