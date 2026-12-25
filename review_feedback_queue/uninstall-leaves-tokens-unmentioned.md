# Uninstall leaves the user's GitHub token and API credentials on the host without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user gave a remote server a GitHub token and an API key through Host settings. When the project ends they uninstall
Farhelm from the server, perhaps before handing it back. The question and the notice afterwards say only that "data" was
kept. The token and the key are still in readable files on that machine, and since the host has left the list, Farhelm
can no longer remove them.

## Details

Farhelm delivers these as `<state_dir>/agent-credentials` and `<state_dir>/github-token`
(`crates/farhelm-supervisor/src/service/credential_files.rs:4-6`). Uninstall keeps that directory. No step of its plan
removes the two files, and the note at `crates/farhelm-helm/src/provisioning/plan.rs:562` reads "Kept: the host's
Farhelm data in <path>. Deleting that directory by hand removes the data too." The notice reads "Removed from <name> ·
data kept" (`crates/gui/farhelm-gui/src/hosts/uninstall.rs:567-569`).

A normal uninstall runs while the host is connected, so Farhelm could remove both files first, as it does when the user
clears a credentials choice. The website says that delivered files stay on a host that is "offline or removed"
(`manage-hosts.mdx:65`), in the section about credentials. Its Uninstall section does not mention them.

Verify by reading the plan's steps for a host with delivered credentials. Fix: remove the two files as a step of the
uninstall while the host is connected. At the least, name them in the note when the host has credentials, and say that
setting the credentials to None first removes them.

Bucket: `highest`. A security consequence the user is not told about: their secrets outlive the action they chose to
clean the machine. The files are private to the user's own account there, and the path is named, so `high` is
defensible. Whether this crosses into `highest` depends on who gets the machine next, which could not be settled, so the
higher bucket is used.

Confidence: confirmed from source for the files, the plan and the words. The warning that main added to the uninstall
plan since then is about unchecked sessions only, so the gap is still there at `f3cacd97a`.

Possible cover: R-S8F1D (`crates/farhelm-helm/src/credentials/CONTRACT.md`) lists this as an accepted gap: "Uninstalling
Farhelm there keeps the data directory, which is that state directory". R-42X20 says the same. Both accept that the
files stay. Neither says that the user need not be told, and that is the finding here. If triage reads the acceptance as
covering the silence too, this entry is settled.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
