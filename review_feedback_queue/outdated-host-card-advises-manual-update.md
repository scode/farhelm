# The session card still suggests Update while an automatic update runs

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A session on an older host now explains where to choose Update. The card gives the same advice while Farhelm is already
updating that host. The user needs to know the update is in progress.

## Details

Bucket: `other`. Automatic updates usually clear this state. The remaining question is what the card should show during
an update. The original review suggested naming the host and saying that Farhelm is updating it.

The original review traced the message from `skew_remediation` through the Hosts panel to the session card. This finding
comes from reading the source, without a runtime reproduction.
