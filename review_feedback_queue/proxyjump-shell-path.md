# ProxyJump sign-in still depends on the shell finding ssh after it replaces PATH

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A jump host can still fail to sign in if the shell changes which SSH client is available.

## Details

### Source from `ssh/l1`

Change under review: 4062c389233031098d7387a14369cf2fa122facf

Location: `crates/farhelm-helm/src/askpass.rs:242`

Under crates/farhelm-helm/src/, transport.rs:173,418-419 and provisioning/service.rs:883 supply bare ssh.
ssh_sign_in.rs:234-296 takes it unchanged and passes it to the helper via ASKPASS_SSH_PROGRAM_ENV. askpass.rs:230-244
executes that name on the shell's new PATH. Only argv[0] is absolute. A startup PATH missing ssh therefore still fails,
or another installed client can run. Additional test evidence at ssh_sign_in/tests.rs:736-779 resets PATH to
/nonexistent but the simulated helper just echoes arguments without launching ssh. Compare the test at
askpass.rs:254-262 which passes an absolute /bin/sh. Resolve the executable on the helm PATH before handing it to the
helper. This is incomplete coverage of the promised fix, pre-existing for this case.

Suggested bucket: other, uncommon shell configuration. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
