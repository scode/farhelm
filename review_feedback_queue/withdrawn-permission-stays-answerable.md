# A permission request that the agent has given up on still asks for an answer

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user is away for a few minutes. A background worker of the agent asks to run a command, stops waiting and goes on
without it. The session still reads as waiting, and the request is still there. The user comes back, reads the command
and allows it. The conversation records the answer, but the command never runs. New prompts were held back behind the
request in the meantime.

## Details

`on_cancel_request` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:4362-4374`) handles the protocol's
`$/cancel_request` for question forms only. Its comment says that a permission request stays, as it always has, until a
cancel of the turn or its end settles it. An answer given later is sent and recorded like any other. While a request
waits, prompts are held (R-ATSYP). A request can also wait with no turn open, and then there is no turn to stop.

A fix would withdraw the matching permission request as a form is withdrawn, answer it as cancelled, and say in its row
that it was withdrawn. An answer already taken must stand, as R-FW5K0 says for forms.

Confidence: confirmed from source that the message is ignored. Unverified premise: that an agent in use sends it when it
gives up on a permission request. `efforts/direct-agent-experience.md`, "What Google documents about background work",
quotes a release note about a 60-second permission timeout for some workers. If such a worker says nothing, Farhelm
can't know.

Suggested bucket: `other`.

Possible cover: R-FW5K0 withdraws a waiting question on `$/cancel_request`, and R-GB1W8 says that one naming a
permission request 'changes nothing'. Neither gives a reason. FILTER.md's filter on harm without an established route
may match, if triage finds that the release note doesn't support the premise.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
