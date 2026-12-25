# An export damaged or unpacked on the way is called 'not a Farhelm configuration file'

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user moves their exported file to a new computer through a cloud drive or a browser download. The download stops
early, or the browser unpacks the outer layer and leaves a `.tar` file. Farhelm then says 'this is not a Farhelm
configuration file'. The user knows that Farhelm made it, so they suspect the export or the version, export again and
may meet the same thing. Nothing suggests that the file is incomplete or was changed on the way.

## Details

`unpack` (`crates/farhelm-helm/src/store/config_bundle.rs:1666-1713`) always reads the bytes through a gzip decoder and
turns every error into the one sentence `NOT_A_BUNDLE` (line 1667): a stream that ends early, a file that is not
compressed, and a file that was never an export. An archive packed again with an ordinary tool gets 'this configuration
file holds something other than plain files' (line 1682), also with no advice.

A fix tells a gzip stream that ends early apart from a file that never was one, recognizes a bare tar archive by its
header, and says 'This file is incomplete or was changed on the way. Copy the original .tar.gz again.' It can stay a
fixed sentence, as `R-XQSR9` requires.

Verify with a store test that loads an export cut to half its length, and one that loads its uncompressed tar.

Confidence: likely. The error mapping is confirmed from source. The unverified premise is that a common browser setting
unpacks such downloads (Safari's option to open safe files is the expected cause); the cut-short copy does not depend on
it. Suggested bucket: `other`; the refusal is safe and copying again helps once the user thinks of it. Possible cover:
`R-XQSR9` requires fixed refusals that name no value from the file, and does not ask for this one to be vague.

This comes from the whole-product user-experience review. It was read from source, not run. The code was unchanged on
main when this was recorded.
