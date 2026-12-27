# Umask 002 breaks guest setup's positive fixture and lets config refusal cases pass for the wrong reason

Reviewed commit: 45da46ec34a362cc554d05d95200ab63dc531072

## TLDR

A developer using a shared-group umask gets a false failure testing the guest setup.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `brick-1/f1` at `releasing/mac-vm-test/test_guest_inference.py:86`.

In releasing/mac-vm-test/test_guest_inference.py:80-88 the success fixture explicitly sets directory mode but uses
write_text for the new config, creating 0666 masked by the runner's umask. Under 002 this gives 0664. Trace
guest_inference.py:66-84 where only directory permissions are tightened and config mode & 022 fails before catalog
access. Set fixture config to 0600 explicitly after creation. Source analysis only. Revised to pinpoint the file mode
check at line 82. Synthesis extension: test_guest_inference.py:165-173 also creates the first ordinary config via
write_text after unlinking the symlink. Under the same umask each malformed or conflicting TOML case is refused at the
file-mode check before parsing. All three assertions (generic refusal, unchanged text, no request) still succeed even if
the specific config checks regress. Set the mode there too and include a valid baseline.

Suggested bucket: other, test portability.

Confidence: confirmed.

Possible cover: none

Proposed drop: none
