# Maintainer tooling: spec-for routing gaps and self-tests that do not pin what they claim

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

Maintainer tooling only. `scripts/spec-for` has two routing defects and one marking defect, and its self-test has three
gaps. Given a directory inside a mixed directory, spec-for treats it as an unclaimed new file and routes to no module.
The old-citation check lets a citation of the retired root specs through when written as its frozen path. The GUI golden
list is marked bookkeeping although spec-for's own rule says test expectations never are. And the self-tests for
`new-id`, the `*-tests/` naming rule and several size budgets would keep passing if those guarantees were removed.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 6
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

NOTE: Bare mentions of the old root specs in the copied records are spelled here as their frozen copies' paths
(`spec-lore/frozen/SPEC.md`, `spec-lore/frozen/SPEC_impl.md`), which the repository's spec checker requires; nothing
else in them was changed.

### A directory given to spec-for inside a mixed directory is rejected as an unclaimed new file.

Reviewer record `c15/f1` (finding); location: scripts/spec-for:1532.

Reviewer's TLDR: An agent that asks which rules govern a directory it is about to change (for example
`scripts/spec-for crates/farhelm-helm/src/ssh`, or any top-level directory such as `crates`, since the root is declared
mixed) gets an error telling it to claim a 'new file' in a module's owns, and a listing with no modules at all: only the
two root files. The directory exists and is not new; the advice (write a claim) is wrong for it, and the agent gets no
module rules for the area it is working in.

owners_of (scripts/spec-for:1502-1540 at tip; 7e68290a38 owners_of) treats every input whose parent directory is
declared `mixed` and that no claim covers as an unclaimed new file (line 1533-1536), without asking whether the input is
a directory of the tree (Tree.dirs). The CLI anticipates directory inputs: dispatch's missing-path warning tests
mapping.tree.exists(path), which is true for directories (Tree.exists checks self.dirs), and `check --warnings PATH`
filters by directories explicitly; but resolution has no directory case. CONTRACT/index.md:3 declares `mixed = ["."]`,
so every top-level directory input (`crates`, `scripts`, `website`) fails; module manifests declare many mixed source
directories (crates/farhelm-helm/src, crates/farhelm-supervisor/src, crates/gui/farhelm-gui/src ...), so any
subdirectory of those that is not itself a module fails too. Observed at tip (read-only run):
`python3 -B scripts/spec-for crates` prints
`error: new file in mixed directory . must be claimed by a module's owns (crates)` and `-> modules none`;
`scripts/spec-for crates/farhelm-helm/src/ssh` (and with a trailing slash) prints the same error for
crates/farhelm-helm/src and `-> modules none`, exit 1. Fix: in owners_of (or before it, in resolve), treat an input that
is a directory of the tree (path in mapping.tree.dirs and not in tree.paths) as a directory: route it to its nearest
module (and the modules owning files under it, or claims under it), or refuse it with a clear 'give file paths, not a
directory' usage error; either way not the mixed-directory claim error.

Reviewer's suggested bucket: other (tooling usability; the run exits 1 with an error, so the drop of module rules is
visible rather than silent, but the message misdirects the reader toward writing a claim).

Confidence: confirmed (source, plus read-only runs at tip).

proposed_drop: none

possible_cover: none known

### The old-citation check skips any mention preceded by a slash path, including the frozen copy of the old root spec itself.

Reviewer record `c15/f2` (finding); location: scripts/spec-for:3159.

Reviewer's TLDR: After the cutover, `spec-for check` is supposed to fail on any text outside the frozen material that
still cites the old spec-lore/frozen/SPEC.md or spec-lore/frozen/SPEC_impl.md, so every such citation gets rewired to a
rule ID. A comment or doc that writes the citation as `spec-lore/frozen/SPEC_impl.md, "Drafts"` (or
`spec-lore/frozen/SPEC.md:123`) passes the check, although it cites exactly the retired text the check exists to keep
out of live code and docs.

old_citations (scripts/spec-for:3124-3170 at tip; same in 7e68290a38) computes the token prefix before each
OLD_SPEC_MENTION match and skips the mention whenever the prefix holds a `/` other than pure ./ and ../ segments (line
3159-3161), on the stated premise that a path prefix 'names another document' (docs/readme-hero/SPEC.md). That premise
is false for the frozen copies: `spec-lore/frozen/SPEC.md` and `spec-lore/frozen/SPEC_impl.md` are the old root specs.
The module docstring's check 12 says 'after the cutover, nothing outside the exempt material cites the old root specs',
and the error text tells the writer to 'cite the rule ID instead (spec-for --old finds it)'; a frozen-path citation
evades both. Nothing in the tree outside exempt paths uses this form today (git grep for frozen/SPEC outside spec-lore,
lore, plans, the queue and triage files finds only scripts/test-spec-for.py fixtures, which are exempt), so this is a
latent gap rather than a live miss. Fix: treat a prefix that resolves to the frozen directory (`spec-lore/frozen/`, with
or without leading ./ or ../ segments) as a citation, so only other documents' spec-lore/frozen/SPEC.md files are
skipped; add a self-test case.

Reviewer's suggested bucket: other (structural-check gap with no current instance).

Confidence: confirmed (source).

proposed_drop: none

possible_cover: none known

### The GUI golden list is marked bookkeeping against spec-for's 'fixtures are never marked' rule.

Reviewer record `c17/f1` (finding); location: crates/gui/farhelm-gui/CONTRACT.md:70.

Reviewer's TLDR: A maintainer or agent who changes only the list of accepted GUI reference pictures (for example
re-publishing pictures after a re-render) is told by spec-for to read only the GUI crate's own spec files, not the
product rules those pictures check. A reader of spec-for's documentation would believe test expectations always route to
the rules they enforce; for this file they do not.

crates/gui/farhelm-gui/CONTRACT.md:69-71 marks crates/gui/farhelm-gui/tests/goldens.txt as `[[bookkeeping]]`, reason
'the golden check compares against what it names, but no rule governs its lines; the drawing change that re-rendered
them routes on its own'. scripts/spec-for:122-124 ('Bookkeeping paths') says 'Test code and format fixtures are never
marked, even where a test directory holds them: they enforce rules, so a change to them must be read against those
rules', and leaves the check to review of the mark's reason. goldens.txt's header ('one line per picture:
<platform>/<scene>--<appearance>.png <git blob id>') shows each line pins the picture a golden test must reproduce, so
changing a line changes what the test accepts. A bookkeeping path adds only steps 1-3, 8 and 9
(scripts/spec-for:118-121, resolution at 1794-1832): no implemented parts, SHARED contracts or concern triggers. The
reason's argument holds when a drawing change is in the same diff, which is true of every recent commit touching the
file (38a6c2c35, 4992c358a, 2f2daf333 and others), so the impact is limited to a goldens-only change. Counterpoint: the
same commit added 'a marked list may itself live under tests/' (scripts/spec-for:123), which suggests the author had
this file in mind; if that is a deliberate exception, the docstring should say golden lists are allowed and why, so the
stated rule and the shipped mark agree. Fix: drop the mark, or narrow the docstring rule to name the exception. Verify:
`python3 -B scripts/spec-for crates/gui/farhelm-gui/tests/goldens.txt` lists no GUI product part.

Reviewer's suggested bucket: other (maintainer tooling routing; no user-facing effect, and AGENTS.md priority rules keep
tooling-only harm out of highest).

Confidence: likely, premise: that a goldens-only change happens in practice (not observed in recent history); the
contradiction between mark and docstring is confirmed from source.

proposed_drop: none

possible_cover: none

### The new-id self-test does not pin "never one already in use" or "distinct from each other".

Reviewer record `c16/f1` (finding); location: scripts/test-spec-for.py:3401.

Reviewer's TLDR: The self-test that is supposed to guarantee `spec-for new-id` never hands out a rule ID that is already
taken (by a spec, a retired ID in history, or the ledger) would keep passing if that guarantee were deleted. A
regression there would let an agent mint an ID that already names a live or retired rule, so a grep for the ID lands on
two rules, and nothing in the self-test would notice.

`NewIdTest.test_minted_ids_avoid_used_ones_and_each_other` (scripts/test-spec-for.py:2265-2271 at 7e68290a38; 3401-3407
at the tip, same text) passes `used` = 32 made-up IDs (each `R-` and one letter or digit repeated five times) and
mints 50. `new_ids` (scripts/spec-for:2486-2493 at the commit; 3045-3052 at the tip) draws each candidate uniformly with
`secrets.choice` from 32^5 (about 33.5 million) IDs. If the `candidate not in used` filter were removed, the chance that
any of 50 draws hits one of 32 used IDs is about 50*32/33.5M, roughly 5e-5; if the `candidate not in minted` filter were
removed, the chance of a duplicate among 50 draws is about 50^2/2/33.5M, roughly 4e-5. So
`assertFalse(set(minted) & alphabet_ids)` and `assertEqual(len(set(minted)), 50)` pass with overwhelming probability
against a minter that does neither. The CLI half (`test_used_ids_come_from_specs_spec_lore_and_also_files`) checks that
the used set is collected and that `new-id --count 3` prints three tokens, never the printed IDs against that set.
`spec-for check` would still catch two live rules sharing an ID (duplicate-definition check), but not a new rule reusing
a retired, history-only ID (the citation check accepts any ID that is defined or retired; scripts/spec-for:3401 at the
tip). Verify by reading the two functions; no execution needed. Fix: make the used set cover nearly the whole space, or
inject the randomness (patch `secrets.choice` or pass a chooser) so the first candidates drawn are a used ID and a
repeat, and assert they are skipped.

Reviewer's suggested bucket: other (test-quality gap in maintainer tooling).

Confidence: confirmed (from source; the probability argument follows from the code's uniform draw).

proposed_drop: none

possible_cover: none

### The "any test" naming test claims to cover files under a `*-tests/` directory but its only such example also matches `*.test.mjs`.

Reviewer record `c16/f2` (finding); location: scripts/test-spec-for.py:511.

Reviewer's TLDR: An agent editing a JavaScript test helper or the vendored pair-tests crate is told by `spec-for` to
read the validation instructions only because of the `*-tests/` directory rule. The self-test says it pins that rule but
would keep passing if the rule were deleted, so such files could silently lose that routing.

`InstructionsParserTest.test_any_test_covers_the_repositorys_test_naming_conventions` (scripts/test-spec-for.py:478-492
at 7e68290a38; 511-525 at the tip, same text) lists in its Spec line "files under a *-tests/ directory", and its one
example of that is `crates/farhelm-supervisor/asset-js-tests/omp-conversation.test.mjs`, which `is_test_path`
(scripts/spec-for:844-861 at the commit; 932-949 at the tip) already accepts through `base.endswith(".test.mjs")`.
Deleting the `any(d.endswith("-tests") for d in directories)` clause leaves every assertion passing. Real tracked files
depend on that clause alone for `.agents/validation.md`:
`crates/farhelm-supervisor/asset-js-tests/mock-child-process.mjs`,
`crates/farhelm-supervisor/asset-js-tests/scenarios.mjs` and the `vendor/pair-tests/` crate
(`git ls-files | grep -- -tests/`); no other Instructions-by-path entry routes them to that file (vendor/pair-tests
still gets vendor/README.md from the `vendor/` prefix). Verify by reading the test and `is_test_path`. Fix: add an
example under a `-tests/` directory that matches no other clause (e.g.
`crates/farhelm-supervisor/asset-js-tests/scenarios.mjs`). The `scripts/test-*` clause is likewise unpinned, but
scripts/ paths already route to the same file through the `scripts/` prefix, so that gap has no routing effect.

Reviewer's suggested bucket: other (test-quality gap in maintainer tooling; the regression would only drop a
process-instruction pointer).

Confidence: confirmed (from source).

proposed_drop: none

possible_cover: none

### Check 8's size budgets are pinned only for single-file INTERNALS/CONTRACT below the root and for the global part.

Reviewer record `c16/f3` (finding); location: scripts/test-spec-for.py:2498.

Reviewer's TLDR: `spec-for check` is the gate that keeps every spec file short enough to be read whole. Three of its
size limits have no self-test: a module split into a CONTRACT/ or INTERNALS/ parts directory is meant to be measured as
a whole, and the root INTERNALS and the ordinary product parts have their own 25 KB budgets. If any of those stopped
being enforced (for example each part of a split module measured on its own), the self-test would still pass and split
modules could grow well past their budget unnoticed.

At 7e68290a38, `budget_errors` (scripts/spec-for:2876-2922) sums `mapping.specs[p].bytes` over `module.contract` /
`module.internals` below the root (the tunables comment at scripts/spec-for:196-199: "Below the root the CONTRACT and
INTERNALS budgets apply to the whole module, across parts"), applies ROOT_INTERNALS_BUDGET to the root INTERNALS and
ROOT_PART_BUDGET to every non-global part. The tests added in that commit cover only `crates/helm/INTERNALS.md` as one
file (scripts/test-spec-for.py:1488 `test_internals_budget_and_allowance`, 1510
`test_each_allowance_kind_waives_only_its_own_dimension`), `crates/proto/CONTRACT.md` as one file (1546
`test_budgets_and_listing_sizes_exclude_front_matter`) and `CONTRACT/global.md` (1582 `test_root_part_budget`); no test
builds a parts directory whose parts are each under budget but together over it, an oversized root INTERNALS.md, or an
oversized non-global root part. At the tip the code moved (scripts/spec-for:3520-3536) and later commits added a
whole-module summary-cap test (`test_a_module_split_into_parts_is_capped_as_a_whole`) and the allowance-waives-nothing
check, but still no test for the whole-module byte budget, the root INTERNALS budget or ROOT_PART_BUDGET (grep of the
tip's scripts/test-spec-for.py for `CONTRACT: CONTRACT is`, `INTERNALS: INTERNALS is`, `root INTERNALS is` finds
nothing; only `product part global is` at 2724). Partial backstop at the tip: the real tree's size allowances for
INTERNALS.md and CONTRACT/keyboard-focus.md (CONTRACT/index.md:135-148) would become "waives nothing" errors if those
two budgets stopped firing; no real manifest records a whole-directory (`CONTRACT`/`INTERNALS`) size allowance, so
nothing backstops the across-parts sum. Fix: add a split-module fixture with two parts each under CONTRACT_BUDGET but
summing over it, and cases for the root INTERNALS and a non-global part.

Reviewer's suggested bucket: other (test-coverage gap in maintainer tooling).

Confidence: confirmed (from source).

proposed_drop: none

possible_cover: none
