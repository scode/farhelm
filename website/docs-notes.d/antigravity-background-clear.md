In `agents/antigravity.md`, the warning that the session stops if Antigravity (Farhelm) can't confirm Guarded still
applies at launch. On `/clear`, Farhelm keeps the old conversation and its current permissions until setup succeeds.
Escape can cancel throughout setup. The app holds messages for the new conversation and gives them back if the clear
fails. Quitting while they wait loses them. See R-QHC43, R-ATSYP and the upgrade exception in R-0STE1.
