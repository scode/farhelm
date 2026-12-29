# Scripted proof drops the configured evidence root and records under /tmp instead

Reviewed commit: 60c3de926ed039aafc4dd00450d90b4c42740ff1

## TLDR

A maintainer collecting test records from a selected temporary directory misses the scripted proof, including failed
runs.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review host-proof/l3 at `scripts/claude-host-proof/run.py:91`.

scripts/claude-host-proof/run.py:91-97 supplies only PATH, HOME and fixture settings to record, which passes this
environment to the recorder itself at line 59. Neither TMPDIR nor FARHELM_TEST_RUN_DEFAULT_ROOT reaches
scripts/record-test-run.py:300-305, so both a selected absolute TMPDIR and a nested recorder's inherited root
(docs/test-run-evidence.md:100-110) fall back to /tmp/farhelm-tmp/test-runs. Verify by tracing those keys from the
caller through Popen. Preserve both location keys for the recorder, keeping the actual helper environment explicit. The
record still exists at the fallback location.

Reviewer priority — other, maintainer evidence routing only. Confidence: confirmed by source.
