# An Intel Mac user is not told that Farhelm needs Apple silicon

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone with an Intel Mac runs the install command and reads that there is no release build for `Darwin x86_64`, with a
link to the releases page. Most people don't know those names. The link suggests that a fitting download might exist,
and the page has only a Linux file with that name. A plain sentence would end the search.

## Details

The text is at `scripts/install.sh:733` and `:738`. The table of downloads (`:73-78`) has Mac builds for `aarch64` only.
The Linux refusal just above (`:717-722`) is in plain words, and `website/src/content/docs/docs/get-started/install.md`
says that Intel Macs are not supported.

To verify, read those lines. `scripts/test-install-sh.sh:1701` pins the present text.

Fix: say `Farhelm needs a Mac with Apple silicon; Intel Macs are not supported.` and drop the link for this case.

Confidence: confirmed from source. The releases page was not opened.

Suggested bucket: `other`. The refusal is right; only its words fail.

Possible cover: R-RXPZT specifies the refusal and not its words.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
