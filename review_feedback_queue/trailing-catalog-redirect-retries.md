# The relay turns catalog redirects into retryable failures, so setup repeats a request the guest test says is attempted once

Reviewed commit: 45da46ec34a362cc554d05d95200ab63dc531072

## TLDR

An incorrectly routed catalog request is retried and reported as a generic catalog failure. A subsequent success can
hide the first redirect.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `brick-1/f6` at `releasing/mac-vm-test/inference_relay.py:216`.

In releasing/mac-vm-test/test_guest_inference.py:135-145 the fake catalog serves 302 directly and asserts one request
and no installed config. In production inference_relay.py:214-216 maps 302 to 502, explicitly tested in
test_inference_relay.py:141-149. guest_inference.py:149-169 treats 502 as temporary and requests the original catalog
again. No redirect is followed. Distinguish permanent redirection from transient upstream failures with a nonretryable
sanitized response, and test through the relay with a request counter.

Suggested bucket: other, diagnostic and retry mismatch in tooling.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
