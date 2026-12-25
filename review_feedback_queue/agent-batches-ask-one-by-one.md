# An agent's job over many sessions asks one card at a time and never says more will follow

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user follows Farhelm's own example and tells an agent to restart all sessions that run Codex. There are eight. A
card appears for the first one. The user allows it and leaves. The second card appears only after the first restart is
done, waits nine minutes and is refused, and the rest are never done. A user who stays has to answer eight nearly equal
cards at unpredictable moments. Nothing says at the start how many will come, and Farhelm's list of waiting requests
never fills, because the requests cannot wait together.

## Details

Bucket: `other`. Tedious and easy to leave half done, but each step is safe to repeat.

The example is in the text given to every agent (`crates/farhelm/src/agent_instructions.rs:85`). The supervisor lets one
change per asking session wait and refuses another after about half a minute
(`crates/farhelm-supervisor/src/service/handlers.rs:3671-3688`). Stop, restart and delete take one session each, so an
agent has no way to ask once for several.

The small fix tells agents in that text to say beforehand how many approvals a job needs, and to mention that the host
can be set to run commands without asking. The larger fix accepts several sessions in one request and lists them on one
card.

Confidence: confirmed from source that the cards come one at a time. How an agent words the situation was not observed.

Coverage: `R-3C414` says that the asking session's next change is refused while an earlier one waits, without a reason.
`R-DBDD3` covers a different remedy, a standing policy for other hosts.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
