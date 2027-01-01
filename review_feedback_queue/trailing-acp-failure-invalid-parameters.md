# ACP’s post-failure reply list omits invalid parameters for a recognized form request

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A failed session can still tell an agent its form was malformed. The revised rules could lead a maintainer to cancel
that form instead.

## Details

Review report compact-1/l1 on 2762a263967539d0ead868ec40db592337428506

Source confirms the lead. crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:661-663,945-947 permits only “form
cancellations” and “unsupported-request protocol errors (R-GB1W8)” for forms and unsupported methods. R-FW5K0 at
2645-2654 gives malformed parameters priority over failed start. acp.rs:6406-6410,4804-4814 sends a recognized request
to on_elicitation separately from method-not-found. Lines 5201-5221 send INVALID_PARAMS before checking failure.
Explicitly include invalid-parameter replies for recognized forms in both summary and detail or defer to the ordered
table for all form replies.

Suggested bucket: other, documentation ambiguity with no demonstrated runtime regression.

Confidence: confirmed by source. The broad word “unsupported” could be read to include invalid params but the cited
method rule does not specify that response.

Possible cover: R-FW5K0 defines the correct order.

Proposed drop: none
