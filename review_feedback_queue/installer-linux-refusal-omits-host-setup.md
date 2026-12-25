# Running the installer on a Linux server doesn't explain how to use that server

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Installing the tool on the server where the agents will run is a natural first move. The installer refuses, and says
that Linux remains supported for session hosts and that the app runs on Linux with its own helm. A newcomer knows
neither term. They may conclude that Farhelm can't use this server, when all they need is to install the app on a Mac
and add the server there.

## Details

The text is at `scripts/install.sh:714-723`. It offers only opening an issue as a next step.
`website/src/content/docs/docs/get-started/install.md` says that Linux machines are supported as remote hosts and links
to how to add one.

Fix: say
`To run agents on this Linux machine, install Farhelm on your Mac and add this machine there as a host. You don't need to install anything here by hand.`,
with the link to that page. Drop the word helm. Keep the sentence about asking for a Linux build of the app.

Confidence: confirmed from source.

Suggested bucket: `other`. Nothing breaks, but it can turn away a new user at the first step.

Possible cover: R-AXJCJ says that installing on hosts is the app's job. It does not cover this text.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
