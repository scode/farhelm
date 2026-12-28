# A startup file that floods stderr can offer Forget on an answering host

Reviewed commit: 0c5a43da32d12729842b34ffd03df7fabd769e77

## TLDR

Likely, based on source inspection. On an SSH container host with no recorded machine and account, a startup file that
writes more than 64 KiB to stderr before Farhelm's command starts makes the check stop before the start marker. Farhelm
then says the host did not answer and offers to forget it.

## Details

This is what remains of a wider finding (reviewer record `host-2/l3`). The change for plan
`respect-container-probe-answers` fixed the case where the command had already started when stderr passed the limit. It
narrowed this item to the flood before the marker.

R-S6JK2 excludes answering hosts without a recorded identity. The login shell runs its startup files before the
requested command, so their stderr comes before the marker. When stderr passes the limit, capture kills the local `ssh`
(`wait_for_capture` in `crates/farhelm-helm/src/provisioning/backend.rs`). Farhelm has then seen no marker and no
stdout, so `PodmanPlaces::identify` in `crates/farhelm-helm/src/environment/podman_probe.rs` returns `NoAnswer`. Both
the offer and the confirmation accept that.

Stderr alone can't prove the host answered, because the local SSH client writes there too. A fix would keep draining and
discarding stderr past the limit until the marker, the exit or the deadline. That changes the capture shared with other
commands.

Suggested bucket: other, misleading eligibility and diagnosis. Dropping records still requires explicit confirmation
covering those records.

Confidence: likely. It needs a host without a recorded machine and account and a very noisy startup file. The outcome
can vary when the output is only just over the limit.

Possible cover: none
