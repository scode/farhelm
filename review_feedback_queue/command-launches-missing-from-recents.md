# Sessions started from the Command tab never appear among recent setups, and nothing says so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts their own script every day from New's Command tab. The Recent list beside the form offers only agent and
shell setups, also while the Command tab is open, and "recent:myscript" answers "No recent setup matches". They type the
command again each time, or work out for themselves that Clone or a saved template would help.

## Details

A history entry holds an agent selection. `record_launch_history` (crates/farhelm-helm/src/store.rs:218-226) returns
without writing when the launch carries none, which is every command launch. The launch still takes a place in the
shared window of 100, and its folder is remembered. The side list is drawn on both tabs and does not say what it covers.

To verify, launch a command from the Command tab and open New again.

A fix would either remember command launches too, or say on the Command tab that recent setups cover agent launches and
point to Save as template. The second is the small one.

Confidence: confirmed from source. Bucket: `other`; Clone and templates do the job. Possible cover for triage to judge:
R-5QZ93 speaks of "successful agent-launch combinations" and R-6AHDZ calls suggestions projections of agent launches.
Both describe the limit and give no reason for it. This finding came from the whole-product user-experience review and
was read from source, not run.
