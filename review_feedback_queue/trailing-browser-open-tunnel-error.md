# Browser launch errors say the port could not open even after the tunnel was published

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A failed browser launch can leave a working tunnel while the notice says the port failed to open.

## Details

Review report checkout-2/l2 on 2486f996058fa91c7bf2ac77f67614ae5c334b2f

crates/farhelm-helm/src/tunnels.rs:547-604 publishes or reuses the listener before calling the browser. The source tests
in the same file at :1444-1479 and :1594-1604 explicitly check that the listener remains listed after browser refusal or
timeout. The HTTP route at :681-687 returns the failure to the GUI. Failure leaves it alone and timeout explicitly says
the page may still appear. Follow these errors to crates/gui/farhelm-gui/src/terminal/tunnels.rs:720-733 and 516-525. At
:521 every open reply refused by the helm gets “Couldn’t open port”, even though only the browser failed and the
refreshed list can show that tunnel. Use a neutral destination prefix such as “Link to port … on …” with the actual
reason. Check the browser error and timeout paths as well as the pre-publication refusal.

Suggested bucket: other, diagnostic or specification accuracy without loss of work. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
