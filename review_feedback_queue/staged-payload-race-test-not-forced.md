# The test for two hosts first using a staged release at once does not force the race it claims to

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The test guarding against 'setting up two hosts at once fails on first use of a staged release folder' catches that
failure only when the timing happens to line up. If the bug came back, the suite could stay green.

## Details

Bucket: `other`. Test strength only; the shipped code behaves as intended today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-6/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning.rs:17463`

The comment at `provisioning.rs:17463` claims the shared barrier means neither task's 'cache absent' observation can be
sequenced strictly after the other has finished creating the directory. A tokio Barrier only releases both tasks; it
orders nothing after the release. The racing window lies between `symlink_metadata` returning `NotFound` and
`DirBuilder::create` in `ensure_private_extracted_dir` (`crates/farhelm-helm/src/provisioning/payloads.rs:455-461`). If
one task finishes the mkdir first, the other takes the already-exists branch (`payloads.rs:457`) and the test passes
even with the `AlreadyExists` arm (`payloads.rs:461-468`) removed. The final assertions (a plain directory, mode 0700)
hold in that case too. No hook or hold sits between the lookup and the create.

Fix: test the loser's path deterministically, for example by driving the `AlreadyExists` arm directly against an
existing directory, or by injecting a step between lookup and create.

Confidence: confirmed from source that the interleaving is not forced; how often it occurs was not measured.
