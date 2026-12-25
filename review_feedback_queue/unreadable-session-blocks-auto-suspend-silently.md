# A session that Farhelm cannot read keeps a sandbox awake without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user leaves a sandbox connected with a finished agent and relies on the 30-minute timer. Farhelm has lost the
ability to read one session's terminal there. The session's row can still show its last state, such as waiting, which
would normally allow suspension. The sandbox stays awake and bills for as long as Farhelm is connected, and nothing on
screen says that suspension is held or why.

## Details

Such a session is listed as Unknown (`crates/farhelm-supervisor/src/service/status.rs:334-336`), and
`sessions_block_idle` counts Unknown as busy (`crates/farhelm-helm/src/environment/auto_suspend.rs:26-35`). It reads the
current status and not the older one that the user sees. `schedule` then drops the timer on every pass without
publishing anything (`:257-263`). The open connection keeps Tensorlake's own timeout from acting.

To verify, read those lines. A fix keeps the hold, which is the safe choice, and shows it on the sandbox's row, for
example 'Not suspending automatically: Farhelm can't read <session>'.

Confidence: confirmed from source.

Suggested bucket: `other`. The cost is real, but it needs an uncommon fault.

Possible cover: R-AM9XZ specifies that Unknown blocks suspension. R-0AT2H says that a reading stuck at Unknown keeps the
sandbox running and billing until it changes or the user suspends it. Its words 'this risk is accepted' stand before
that sentence and concern a frozen session. Neither rule says that the hold may go unmentioned.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
