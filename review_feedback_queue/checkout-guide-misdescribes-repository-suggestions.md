# The managed checkout guide says that Farhelm suggests repositories cloned under the checkout folder

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A new user keeps their repositories in ~/work. The managed checkout guide says that suggestions come from this host's
recent launches and from clones directly under its checkout folder. They set ~/work as the checkout folder and open the
launcher, expecting to find their repositories. Nothing is listed. They may think that the folder was set wrongly and go
back to change a setting that is fine. The guide also implies that suggestions belong to one host, while repositories
used on one host are offered on all of them.

## Details

The sentence is at `docs/github-checkouts.md:60`: "Suggestions come from this host installation's recent launches and
immediate clones under its configured root, without querying GitHub." The route behind the suggestions
(`github_repositories`, crates/farhelm-helm/src/sessions.rs:223) returns only the saved history of repositories launched
from Farhelm.

The rules agree with the code. In `CONTRACT/checkouts.md`, R-4X34Q says that suggestions neither scan host folders nor
search GitHub, and R-4F17H says that the history is shared across all destinations.

A fix changes the text to say that Farhelm suggests repositories launched before, from any host, and that any other one
can be typed as owner/repo. "When discovery is incomplete" in the next sentence should go as well. The website's page on
starting a session already describes the suggestions correctly.

Confidence: confirmed by comparing the guide with the source. Suggested bucket: other. The guide's next sentence already
says that a repository can be typed.

This entry came from the whole-product user-experience review.
