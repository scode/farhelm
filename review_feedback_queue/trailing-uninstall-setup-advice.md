# Some Uninstall refusals still give setup instructions and omit Remove

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Users trying to uninstall from an unsupported host can still be told to run the supervisor manually, without the
alternative of removing the host from their list.

## Details

Review report cleanup-1/l8 on 9b66d496eda4284ad913e2fe2eb0a98ec3bb8788 (incomplete coverage of an existing problem)

Trace crates/farhelm-helm/src/provisioning/backend.rs:3874,5066–5117,5168–5179 into service.rs:3010–3015. Only the
desktop case has operation-specific wording. The Manual arm forwards setup text as Refused. Also the new
inspection_error at service.rs:2876–2887 preserves startup failures but gives no Remove pointer.
provisioning/http.rs:372–410 and crates/gui/farhelm-gui/src/hosts/refusal.rs:106,299–327 show neither gets a Remove
control, and hosts/uninstall.rs:207–225 supplies advice only for sign-in continuation errors. R-RZVT2
(CONTRACT/hosts-provisioning.md:141–144,617–624) calls for a pointer except for connected container dependencies. Give
manual reach refusals an uninstall-specific remedy and add the alternative to the app-facing startup diagnosis without
flattening the typed error. Verify the rendered plan refusal for both paths.

Synthesis extension. After ffe35a6840fe7a5050b80636453f9ed59d7535cc an actor reporting OwnedElsewhere gets Remove via
service.rs:2793–2795 and uninstall_refusal.rs:74–80, but ownership first discovered by a fresh probe still returns only
Take over at service.rs:725–730,2938–2940,2990–2994. The fresh changed-identity case at service.rs:2933–2936 similarly
uses uninstall_refusal.rs:119–128 without Remove. Add the pointer across these refusal paths too. Both refuse before
removal.

Suggested bucket: other, confusing advice on unsupported hosts and setup failures. Confidence: confirmed by source.

Possible cover: R-7WGKD governs startup diagnosis but does not preclude separate advice.

Proposed drop: none
