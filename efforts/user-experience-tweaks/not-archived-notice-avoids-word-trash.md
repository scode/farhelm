# The notice about a checkout left behind talks of archiving

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The Delete question says that the checkout's folder moves to the trash. When that fails, the notice says that the
checkout "was not archived and stays where it is; Farhelm no longer manages it", with a reason such as "moving it would
act on inconsistent ownership evidence". Archiving is a word the user has not met. They look in Trash, find nothing, and
are not told that Farhelm will never remove the folder.

In a sandbox or container the question said that the checkout would be deleted. The same notice then says "not archived"
where it should say that the files were not deleted.

## Details

Bucket: `other`. The path is given and nothing is lost. The cost is confusion and disk space nobody frees.

`crates/farhelm-supervisor/src/service/teardown.rs`:

- 911 to 928: the notice, with "its root's archive folder" for an unclear move. One text serves a checkout meant for the
  trash and one meant for removal (`CheckoutDisposition::Discard`, sandboxes and containers); - 965: the same words for
  a folder that reappeared; - 990 to 1005: "is marked for removal, which finishes at the next start of Farhelm here". In
  a sandbox, "here" is the sandbox's own Farhelm, which the user never starts; - 1204 and 1309 to 1326: the reasons.
  Line 1322 prints a Rust debug value.

The checkout's record is dropped with the session, so the Trash dialog does not list the folder even if it did reach the
trash directory.

Fix: for example "The checkout at PATH could not be moved to the trash and is still there. Farhelm will not remove it,
so delete it yourself when you no longer need it. Reason: ..." For a sandbox or container: "could not be deleted and is
still there". Put the reasons in plain words. Tests in `teardown.rs` pin parts of the text.

Rules: R-SGBA8 says that the app calls the checkout archive "the trash". R-74JV4 (`CONTRACT/sessions-delete.md`)
requires the notice. Its own name for it is the "not-archived notice", which describes the rule and does not prescribe
the words.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
