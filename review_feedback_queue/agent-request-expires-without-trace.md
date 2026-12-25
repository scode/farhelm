# An agent's request expires after nine minutes with no warning before and no trace after

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks for permission to do something and Farhelm shows a card. The user is at lunch. After nine minutes the card
disappears and the agent is told that nobody answered. When the user returns the window looks ordinary. Nothing says
that an agent asked, what it wanted, or that it was refused, so the work has stopped or gone another way without the
user knowing. The only record is a line in that agent's terminal.

A user who is at the desk is not warned either. The card never says it has a time limit, so it can vanish while they
read it. The same happens within seconds when the connection to the agent's host drops.

## Details

Bucket: `high`. Leaving agents to work alone is the normal way to use Farhelm, and a request missed this way stalls the
work without the user knowing. Nothing is lost, because the agent can ask again.

The wait in `crates/farhelm-helm/src/approvals.rs:561-578` ends on an answer, on the deadline, or when the asking host's
connection is gone. The last two return text only to the asking command (`approvals.rs:615-626`). The helm sends the
deadline with every request (`expires_at_ms`, `crates/farhelm-proto/src/approvals.rs:71-75`, documented as being for
display), but only test fixtures in `crates/gui/farhelm-gui/src` mention it.

In the window, `Region::observe` (`crates/gui/farhelm-gui/src/approvals/region.rs:266-290`) drops a request that has
left the list and posts nothing. The only notice about a closed request is `Notice::LateAnswer` (`notices.rs:76-86`),
and it needs the user to have pressed an answer after the end (`approvals/answers.rs:196-214`). The nine minutes are
stated only on the website's approve-agent-requests page.

To verify, read those paths, or let a request expire in a region test and look for a notice. A fix shows the time left
on the card, at least near the end, and leaves a dismissible notice or a notices bell entry naming the session, the
action and the host of a request that ended unanswered. The card should allow for clock difference between the helm and
the window, as the field's own comment warns.

Confidence: confirmed from source.

Coverage: `R-DKHMF` specifies the nine minutes and that the card disappears. Its reason explains the length of the wait
and does not mention the silence. `R-3CS6X` says approval cards send no ntfy alert, without a reason; an in-app notice
is not affected by it.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
