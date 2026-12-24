# Setup and Update make their last host checks before the release download and never repeat them

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Right before changing a host, Farhelm checks that it is still the same machine, is not owned by another Farhelm, does
not run a newer version, and (on a Mac with no supervisor) does not have the desktop app. If the release then has to be
downloaded first, minutes can pass before the host is changed. A host that gets the Farhelm app or a newer Farhelm in
that time is set up or updated over anyway.

## Details

Bucket: `other`. It needs an outside change to the same host during the download, and no loss of data was established:
an older supervisor refuses a newer database (`R-DKVDX`), and on a Mac the bad case is sharing the app's installation
(`R-H1T6N`). An established route to lost sessions or data would move it to `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-payloads-1/c6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-CAMDZ` asks for a final check for the app 'before writing to the Mac', which is met
literally. No rule accepts the gap.

Location: `crates/farhelm-helm/src/provisioning/service.rs:3867`

`revalidate()` (`service.rs:3270`) makes the final checks: owner, identity, `downgrade_refusal`, `schema_refusal` and
`upgrade_floor_refusal` (:3425-3428, :3490-3493) and, when no supervisor answers on a Mac, inspect and
`matches_mac_reach` (:3379-3385, :3525-3530). `revalidate_and_execute` (:3191) then calls execute, and `execute_actions`
awaits `prepare_payloads` (:3867), which on a cold cache is the whole download with no overall limit (R-AZHTV). A search
of `service.rs`, `crates/farhelm-helm/src/provisioning/backend.rs`, `crates/farhelm-helm/src/provisioning/plan.rs`,
`crates/farhelm-helm/src/provisioning/installation.rs` and `tensorlake_backend.rs` finds those checks only in planning
and revalidate. The steps themselves check other things: `ensure_directories` only creates folders and sets modes;
`upload_source` and `install_uploaded_source` (`backend.rs:1625-1755`) compare file digests; restart (`backend.rs`, fn
restart) runs only systemctl restart; the Mac `start_script` (`crates/farhelm-helm/src/provisioning/macos.rs:116`)
refuses a loaded job with another plist path but does not look for the app, the version or the owner. The code treats a
gap like this as worth closing: the comment at the Mac check says 'The desktop app can be installed while the setup
question is open without any supervisor answering', and the version check says the host 'may have been updated by other
means between planning and this confirmation'. The download reopens a gap of the same length.

Route: Add host or Update on a cold cache over a slow link, plus an outside change to the same host before the download
ends.

How to verify: hold a fixture release's archive response, change what the scripted host reports, release the response,
and see that the steps run.

Fix: fetch the payload before the run's sign-in and revalidation; the same change also stops an answered sign-in from
expiring during the download.

Confidence: confirmed from source for the order and the missing repeat; the consequences are from the rules, not traced
or observed.

Possible cover: R-CAMDZ asks for a final check for the app 'before writing to the Mac', which is met literally. No rule
accepts the gap.

By `R-DKVDX` the bad case for a downgrade is a supervisor that refuses its database. For the Mac it is sharing the app's
installation (`R-H1T6N`). No loss of data was established.
