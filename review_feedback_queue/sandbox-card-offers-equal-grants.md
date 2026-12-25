# For an agent in a sandbox, the card offers two standing permissions that do the same thing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent in a sandbox asks to start a second session there. The card offers "Always allow on sandbox-1 only" and "Always
allow from sandbox-1". The help on the first says "Requests for other hosts still ask", which implies that the second
would let this agent act on the user's other machines. Farhelm never lets a sandboxed agent do that. A careful user
worries over a choice that makes no difference.

## Details

Bucket: `other`. A needless choice with no wrong result.

`answers` (`crates/gui/farhelm-gui/src/approvals/model.rs:1319-1335`) adds the narrow button when the request stays on
the asking host, and always adds the broad one beside it. For an agent in an environment every allowed session action
stays there (`R-53E06`), and template and host commands are refused (`R-DFYFM`). The card has nothing that says the
asking host is an environment.

A fix offers only the narrow button for such hosts, which needs the request to say what kind of host asks.

Confidence: confirmed from source and the cited rules.

Coverage: `R-A0TVB` gives environments the ordinary approval rules and their own permission settings. It does not
discuss offering two equal answers. The broad button's words are in `always-allow-hides-fleet-reach`; fix the two
together.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
