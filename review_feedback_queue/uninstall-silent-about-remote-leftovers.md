# Uninstall never mentions remote hosts or cloud sandboxes that stay behind

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm on remote hosts has to be uninstalled from the app, and cloud sandboxes are deleted there too, so both must
happen before the app is removed. The uninstall command speaks only of local sessions. The user confirms, reads
`Farhelm uninstalled`, and later finds that a server still runs Farhelm and its agents, or that a sandbox's storage is
still being charged. The app that could end either is gone.

## Details

The preview (`crates/farhelm/src/uninstall.rs:97-99`, `:153-154`) and the closing text (`:208`) mention no other
machine. Typing `farhelm uninstall` on the server does not help, since it refuses there.

The website's guide starts with uninstalling remote hosts first
(`website/src/content/docs/docs/get-started/uninstall.md`), so the project knows that the order matters, but the guide
does not mention sandboxes either. The sandbox page says that snapshot storage goes on billing while a sandbox is
suspended (`website/src/content/docs/docs/using/tensorlake-sandboxes.md:16-17`). The guide's optional step of deleting
the data folder also removes the list of hosts and the saved credentials, so even a reinstall then starts without them.

Fix: one unconditional sentence in the plan, before the question: remote hosts and cloud sandboxes are not touched and
can keep running or costing money; to remove them, cancel and use Uninstall or Delete sandbox in the app first. It needs
no contact with a host and no reading of the data. Add sandboxes to the guide's first step.

Confidence: confirmed from source and pages that nothing warns. The billing statement is the documentation's own. That a
reinstall with the kept data brings the hosts back was not traced.

Suggested bucket: `other`. Both can be repaired afterwards, by reinstalling or in the provider's own dashboard.
Sandboxes are an experimental feature.

Possible cover: R-H54G9 and R-Q91RA say that uninstall leaves remote hosts and their sessions alone. The sandbox guide
makes the user responsible for what is billed. None accepts leaving this out of the output.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.

Each Tensorlake recipe also keeps one or two snapshots in the user's account, and they go on being billed. The sentence
and the guides, `website/src/content/docs/docs/using/update-and-uninstall.md` included, should therefore say to delete
recipes as well as sandboxes first, or to remove both in Tensorlake's dashboard.

On a new computer, the list of leftover sandboxes in Settings says "None found", which the user takes to mean that
nothing is left. The list reads only sandboxes (`crates/farhelm-helm/src/tensorlake/orphans.rs:145-172`), and Farhelm
cannot simply recognize another installation's snapshots. A line under the list should say that it does not cover them.
R-HXMHF limits the list to sandboxes and does not address these words.
