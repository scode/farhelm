# A new checkout refused for its model tells the user to review the folder path

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user picks a GitHub repository for a new checkout and types a model name that Farhelm refuses. The folder shown is
fine. Launch answers: "Not launched. managed checkout was not accepted: model id must be one literal non-option argument
without whitespace or control characters. Nothing was created. Review the updated folder path and press Launch again."
The path has not changed and is not the problem, and pressing Launch again gives the same message. With an ordinary
folder the same mistake shows only the sentence about the model.

## Details

For a checkout the helm prepares the launch inside a block whose every error is wrapped in `FreshCreateUnaccepted`
(`crates/farhelm-helm/src/sessions.rs:2618-2647`), whose text is "managed checkout was not accepted"
(`crates/farhelm-helm/src/lib.rs:2041`). `create_mode` runs in that block, so model refusals pass through it
(`crates/farhelm-helm/src/launches.rs:1580-1605`). Other causes there are a custom agent that was removed, custom flags
that are not valid, and changed checkout settings. `http_error` (`lib.rs:1885-1899`) prints the whole error chain and
marks the create as never accepted.

The launcher then adds `NOTHING_ACCEPTED` (`crates/gui/farhelm-gui/src/launcher/view/checkout.rs:93`) through
`refusal_suffix` (`:553-568`) for every marked refusal while a repository is chosen, and asks for a new preview, which
cannot help. The launcher does not catch these models before the press. The test near `launcher/checkout_tests.rs:1583`
scripts the words without the prefix, so it does not show the problem.

Fix: keep the marker's own text out of the reply, and give the folder advice only when the refusal is about the folder
or its preview.

To verify, launch a checkout with a model ID that contains a space and read the alert.

Confidence: confirmed from source. Suggested bucket: `other`; the real reason is in the message, between two misleading
parts.

Possible cover: R-QH0VN covers what the marker means for trying again, and R-3AJV4 the case of a folder that was taken
meanwhile. Neither covers these words for other refusals.

Found by the whole-product user-experience review. Source reading only; nothing was run.
