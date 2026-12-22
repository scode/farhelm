# Skip session confirmations: the open-tabs question covers single deletes only

With the switch on, deleting one session that has open terminal tabs still asks. A bulk Delete of marked sessions does
not ask about open tabs, so it can close running terminals on the first click. The in-app help had lost the words "a
single" and has them again.

Rules: R-0CP42 in `CONTRACT/destructive-consent.md`, R-PAD9D in `CONTRACT/sessions-delete.md`. The Sessions section of
the Settings page still states the exception for any session with open tabs; "Stop, restart, and resume" has it right.
