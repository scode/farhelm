# A crash during a recipe upload can leave the helm’s temporary copy outside the new removal process

Reviewed commit: 5ece02f30c63e222fd0371531ec18a09aca98e96

## TLDR

If the desktop process dies during delivery, later clearing the credential on the host can leave an extra copy on the
machine running Farhelm.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `credentials-1/l5` at `crates/farhelm-helm/src/provisioning/backend.rs:3528`.

Commit `5ece02f30c63e222fd0371531ec18a09aca98e96` (new removal contract and sweep, local staging predates the change).

Source only. provisioning/credential_delivery.rs:2003-2011 passes the file bytes to
provisioning/backend.rs:680-689,3518-3547, which writes a named local temporary file, then awaits the entire
installation with that file still linked. Abrupt process death bypasses destructor cleanup. The new removal at
credential_delivery.rs:2018-2024 examines only the remote state directory and its slot prefix.
CONTRACT/environments-credentials.md:72,382-388 says removal includes Farhelm’s own temporary copies, without
distinguishing the local upload source. Discovery 1: credentials-2 confirms local staging is separate from its takeover
work. The host cleanup cannot cover the local source even with a confirmed remote reply. Scope uncertainty remains.
Trace the file lifetime across install_source. Stream the in-memory source or use an anonymous temporary with an open
handle. Clarify the scope if the guarantee deliberately covers destination files alone.

Suggested bucket: highest, a withdrawn credential can persist in a separate local copy. Exposure to a different account
is not established.

Confidence: confirmed on abrupt death by source, scope of promise uncertain.

Possible cover: R-42X20 and R-GNY02 may intend only host-side files. R-7NVTN restricts startup sweeps, not avoiding a
named file.

Proposed drop: none
