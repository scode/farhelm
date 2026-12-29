# The import test checks covered text and would miss loss of the visible busy state

Reviewed commit: 071c404dffc1761feb61c8402aeb8f42e9a8e8e7

## TLDR

Users see the confirmation buttons dim while replacement runs. The test could still pass if the question stopped showing
that change.

## Details

Review settings-6/l3 at 071c404dffc1761feb61c8402aeb8f42e9a8e8e7

Narrowed to coverage after rechecking visible status. Under crates/gui/farhelm-gui/src/,
settings/transfer_tests.rs:2634-2636 checks “Importing…” by frame-wide ID (settings/tests.rs:5423-5428). This proves a
phase transition in settings/transfer.rs:859,239,270-277. Its centered layer (508) is behind the larger centered
confirmation (1144-1216,1248, layers.rs:149-150, components/dialog.rs:711-722). The actual visible change is
prompt.rs:964-969,1253-1294 setting both answers busy, which changes their appearance and aria-disabled state
(components/button.rs:916,960,1253). hosts/progress.rs:350 supplies no separate progress. To verify the gap, trace the
independent input guards at prompt.rs:958,2162-2169. Even without the foreground busy styling they would still block
Cancel and repeated attempts in transfer_tests.rs:345-351. Assert the foreground answers' busy presentation while the
reply is held, or add visible status to that question and assert it there.

Suggested bucket: other. Test coverage only. R-5YFKT says “Show progress.” It does not prescribe wording, so the covered
text alone does not establish a separate implementation violation. Confidence: confirmed by source, no runtime
observation.

Possible coverage: R-YBFYG requires the question to stay up. Related implementation may be covered by neighbouring
review.
