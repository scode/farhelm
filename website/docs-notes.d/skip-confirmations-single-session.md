# Skip session confirmations: every Delete of a session with open tabs asks

With the switch on, a bulk Delete of marked sessions now asks when any of them has open terminal tabs, as deleting one
session already did. The question lists all the sessions being deleted, not only the ones with tabs. Bulk Stop still
closes tabs without asking.

Rules: R-PAD9D in `CONTRACT/sessions-delete.md`, R-BTHWQ, R-CR7XB and R-0CP42 in `CONTRACT/destructive-consent.md`.
"Stop, restart, and resume" (`docs/using/stop-restart-resume.mdx`) still limits the exception to "a single session". The
Sessions section of the Settings page already states it for any session with open tabs.
