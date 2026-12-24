# The test that file transfers don't follow redirects sends a redirect without a target

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing goes wrong for the user today. A test that says it guards against file transfers being redirected elsewhere
would stay green if that protection were removed.

## Details

Bucket: `other`. A test gap; the shipped client does not follow redirects.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-crate-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm-client/src/transfers/tests.rs:475`.

`transfers.rs:416-418` builds the client with `redirect::Policy::none()` because 'a redirect would only ever lead away
from' the loopback helm (the requests carry the device credential and file contents). The test
`a_refusal_carries_the_helms_status_and_words` (`tests.rs:459-498`) says in its doc 'a redirect, which the client does
not follow' and includes status 302. The stub's answer() (`tests.rs:106-115`) writes only Content-Length and Connection
headers. reqwest 0.13.5 follows redirects through tower-http's FollowRedirect (reqwest `src/async_impl/client.rs:1035`),
which returns the response unchanged when there is no Location header (tower-http 0.6.11
`src/follow_redirect/mod.rs:301-309`, the same in 0.7.1:350-358), so deleting the .redirect(..) line keeps the test
green. No other test in the file sends a Location.

Verify: read answer() and grep for Location.

Fix: answer 302 with a Location pointing at a second stub and assert that stub never gets a connection.

Confidence: confirmed from source, not executed.

Possible cover: none.
