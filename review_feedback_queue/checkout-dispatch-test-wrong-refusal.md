# The fresh-checkout dispatch test passes for a different refusal than it states

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. A safety test for creating a managed GitHub checkout passes for a different reason
than it states, so it would not notice if a refused create started leaving a checkout or its record behind.

## Details

Bucket: `other`. Test quality only, with no effect for users.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-handlers-2/f1`. Source and contract analysis only, unless the text says
otherwise.

github_checkout_dispatch_paths_preserve_authority_and_require_configuration (handlers.rs:8130; the create case is at
8307-8400) sends a full-authority create whose root is state/missing-checkout-root and comments that it 'must FAIL
CLOSED on this fixture's nonexistent root before anything is launched or durably claimed'. That is no longer the
behavior: Supervisor::validate_destination (crates/farhelm-supervisor/src/service/core.rs, the
create_dir_all(&canonical_root) call at 10350) creates a missing root, as R-JRGQJ and R-1NYXP specify. The binding in
the fixture names basename "bar" with title None, while an untitled checkout is always numbered
(missing_checkout_roots_are_empty_until_create_and_resolve_symlink_ancestors asserts "bar-1" at core.rs:36150), so the
create is refused a few steps later with Conflict 'the checkout name bar is no longer the free name the preview
proposed'. The test accepts any Error whose text lacks 'not supported yet' (handlers.rs:8361-8367), so it cannot tell
these apart. Its doc comment also says the local refusals 'must leave no owned checkout behind', but nothing reads
store.working_copy_rows() or the filesystem; only sessions and the reservation are checked.

How to verify: read the two functions; after the create, missing_root exists.

Fix: correct the comment, assert the kind and message actually expected (or give a valid bar-1 binding and choose an
input that is really refused), and assert that working_copy_rows() is empty and that the checkout directory inside the
root is absent. Do not assert that the root is absent: R-JRGQJ accepts that a refused create may leave an empty root
behind.

The restricted-caller half of the test asserts Unauthorized and no reservation, and can fail for its stated reason.

Confidence: confirmed by source; not run.

Possible cover: none known.
