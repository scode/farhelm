# Several file paths that each take two lines are not links

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a program that wraps its own text lists several absolute paths that each take two lines, none of them is a link,
although a single such path is one.

## Details

Bucket: `other`, as recorded together with the fault that two complete paths on two lines were joined into one. That one
is settled: when the host has no readable file at the joined path, each row's own path is offered (R-1TGWM). This file
keeps the opposite fault, which was added to the finding after its fix was decided and so has no outcome of its own.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9.

Location: `crates/gui/farhelm-grid-model/src/paths.rs`, `cut_path_link` and `path_links`.

The last row of the first path ends in something path-like (`ary/report.pdf`), and the next row starts with a path
(`/home/...`) that could not have fit after it, so `cut_path_link` counts that pair as a possible cut too. The chain
rule in `path_links` then refuses every join, and only the halves remain, which the host does not find.

R-1TGWM says that the exception covers one pair of rows and not chains. It has one path over three rows in mind and does
not mention separate paths. Paths starting with `~/` and bulleted lists are not affected.

A change that recognizes a finished path, for example a head that already ends in a file extension above a tail that
starts with `/`, would stop counting that pair and restore the joins. Test two paths over four rows.

Confidence: confirmed from source, not executed.
