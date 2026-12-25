# When the feedback service refuses a message, the dialog shows only an HTTP number

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone trying Farhelm sends several short notes in a row, or shares an office network with others who do. The feedback
service limits how many messages one network may send, and the next one is refused. The dialog says "Couldn't send
feedback: the feedback service returned an error (HTTP 429). Your text is still here, so you can try again or copy it."
They try again at once and get the same sentence. Nothing says that they have sent too many or that waiting helps. When
the service itself is down they see another bare number.

## Details

`FeedbackForwarder::forward` (`crates/farhelm-helm/src/feedback.rs:100-133`) turns every non-success status into "the
feedback service returned an error (HTTP N)". `failure_words` (`crates/gui/farhelm-gui/src/feedback.rs:251-260`) shows
that sentence as it is, or builds "the request failed (HTTP N)" for an answer the helm's route did not word. The dialog
then appends the advice to try again (`KEPT`, line 86).

`docs/feedback-endpoint.md`, "One-time setup", tells the maintainer to add a firewall rule: a fixed window of 10 minutes
per client IP, about 5 requests, denied over the limit. `website/feedback/handler.js` has no limit of its own. It
answers 502 when GitHub refuses or cannot be reached and 503 when the deployment is not configured.

Unverified premise: that the deployed rule has about that limit and that its denial answers 429. This is hosting
configuration outside the repository, and looking at the rule settles it. Whatever the number is, the user gets only a
code.

A fix maps the limit's status to words such as "too many messages were sent from your network; try again in about ten
minutes", and the 5xx statuses to "the feedback service is having trouble; try again later". The number belongs in the
log, which today gets a line only for a request that got no answer.

Confidence: the wording is confirmed from source; the 429 route is likely, on the premise above. Suggested bucket:
`other`, because it is uncommon and the text is kept. Possible cover: R-MQZ1J
(`CONTRACT/feedback-announcements-help.md`) asks that a failure be told "in plain words". The test
`a_refusal_is_shown_in_plain_words` treats "HTTP 413" as plain, so a fix has to change it.

This came from the whole-product user-experience review. It was read from source and not reproduced.
