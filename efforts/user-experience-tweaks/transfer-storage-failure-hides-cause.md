# When Farhelm's own disk is full, export and import hide the cause and may wrongly say settings were replaced

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A laptop's disk is nearly full, perhaps the reason for moving to a new one. The user exports to a USB stick with plenty
of room and reads only 'Not exported: the configuration could not be exported'. Another destination gives the same
words, because the space is missing in Farhelm's own folder. Importing is worse. The file they choose is reported as one
that could not be read, or, if space runs out after they confirm, the page says the import may have replaced their
configuration and asks them to review all their settings, although nothing was changed.

## Details

Export copies the database into Farhelm's state folder first (`export_config_bundle_as`,
`crates/farhelm-helm/src/store/config_bundle.rs:722`). Any failure there becomes 'the configuration could not be
exported' (`crates/farhelm-helm/src/config_routes.rs:163-170`), and the cause goes only to the log.

Import unpacks into the same folder. A failure is `ConfigBundleError::Storage`, with the text 'the configuration could
not be read or written', and `refusal` (`config_routes.rs:630`) always answers it with status 500. `import_bundle` (line
306) loads the file before it takes any lock, so that failure has certainly changed nothing. The app's
`may_have_replaced` (`crates/gui/farhelm-gui/src/settings/transfer.rs:705`) treats every status of 500 and above as an
unknown outcome, closes the question and says 'The import may have replaced this Farhelm's configuration'. At the
earlier inspection step the line is 'Could not read <file>: the configuration could not be read or written', which
points at the user's file.

The opposite case is wrong too. When the import has committed but the connections to the imported hosts cannot be
started (`config_routes.rs:269-280`), the page says that the import 'may have replaced' the configuration, then that it
'was imported', then to review the settings 'before trying again'.

A fix gives a failure before the transaction an answer that the app reads as 'nothing was changed', gives the committed
case one that says it was imported, and adds a fixed sentence for a full disk that names the need for free space in
Farhelm's folder. Fixed sentences keep `R-TD045`.

Confidence: confirmed from source for the words and the status mapping. The unverified premise is that a full disk is
reported through this path, which was not run. Suggested bucket: `other`; it is rare and nothing is lost. Possible
cover: `R-DCCV6` accepts that a full disk makes operations fail, and says nothing about the message. `R-5YFKT` wants an
unknown outcome reported as one that may have replaced the configuration, and in these cases the helm knows the outcome.
`R-0GZCQ` asks for a concrete, actionable error. The queued plan `config-transfer-is-safe` changes the words for a
destination that cannot be written, not these.

This comes from the whole-product user-experience review. It was read from source, not run. The code was unchanged on
main when this was recorded.
