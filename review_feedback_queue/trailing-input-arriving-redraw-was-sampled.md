# Input arriving after a redraw was sampled can retroactively turn that redraw into work

Reviewed commit: 83becce09e3e70b50f93d61ec2204311cf3b688e

## TLDR

A resized idle shell can move up the list and show Running on a key that produced no output.

## Details

Review misc-5/l9 at 83becce09e3e70b50f93d61ec2204311cf3b688e

Static. In crates/farhelm-supervisor/src/service/ticker.rs:1844-1864, the ticker reads redrawn text and its size before
locking the activity cell. Between those steps service/connection.rs:518-526 can queue a nonempty key and clear the
window at ticker.rs:741-754. Even if the ticker already captured the redraw with no input, lines 775-780,835-853,290-298
then count that difference as fresh generic work. CONTRACT/agent-integration.md:150-152 R-H041Z requires input to arrive
first. This is the opposite direction to l1. Check the pre-input sample with a key producing no visible echo. Retain
input ordering with captured text, e.g. mark sampling with a sequence and discard/re-read a sample straddling input
before consuming the old baseline. Keep emulator reads outside shared input locks.

Suggested bucket: other, narrow timing and transient incorrect status. Confidence: confirmed from ordering in source.

Possible coverage: R-R1Z4Y applies to samples after input. Recognized working content is independent.
