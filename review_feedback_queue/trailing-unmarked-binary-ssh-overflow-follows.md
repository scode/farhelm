# Unmarked binary SSH overflow follows R-18MN3 but contradicts the forced-command advice promised in R-XTWEW

Reviewed commit: eb63d852d135ff501e771573bd78a18ed01cf00d

## TLDR

A login that runs a fixed command and sends more than 64 KiB of binary output can send the user looking for text in
shell startup files.

## Details

Review hosts-7/l6 at eb63d852d135ff501e771573bd78a18ed01cf00d

By source inspection, crates/farhelm-helm/src/ssh/startup_banner.rs:234–251 stops an unmarked stream at overflow. Lines
164–170 select Overflow before checking whether there was any readable text before NUL. Lines 49–52 therefore advise
silencing text even for binary-only output. transport.rs:928–931 feeds this to manager.rs:8312–8316 for an ordinary
failure without exit 255. Compare manager.rs:10230–10249, which covers only a short forced reply. Keep the scan limit
and immediate stop, but use the existing has_startup_text distinction when selecting user advice. This concerns a fixed
command returning a large binary stream, not the size of a normal Farhelm hello.

Suggested bucket: other, uncommon misleading diagnostic, connection already unsupported. Confidence: confirmed by source
for binary output exceeding the budget.

Possible coverage: R-XTWEW and R-D97SY accept inability to connect but require an unmarked binary response to avoid
startup advice.

Synthesis correction: this is a contract conflict. crates/farhelm-helm/src/client/CONTRACT.md R-18MN3 explicitly says
“Startup noise means output beyond the skip limit, or readable text without a start marker at EOF or the deadline.” The
code follows that rule but R-XTWEW and R-D97SY give unconditional assurances about unmarked binary replies. Resolve the
conflict in favor of the product rule per R-STXSN, or explicitly scope those assurances to the budget if that is
intended. #6776 introduces the classifier, subsequent integrations expose the diagnosis.

### Related report from hosts-17/l8

For a login forced to run a different command that returns a long binary stream, Hosts can tell the user to silence
shell startup files instead of explaining that the requested command never ran.

Review hosts-17/l8 at 4002de62c51256fca9f826bad05a827da5bab81b (adds this advice for 255, earlier overflow
classification predates it).

Source only. crates/farhelm-helm/src/ssh/startup_banner.rs:159-174,246-250 classifies over 64 KiB before checking for
readable text ahead of the first NUL. transport.rs:928-931,1037-1051 snapshots this as Overflow and can collect an
already finished child's status 255. manager.rs:8301,8332,8340,8386-8389 now appends that diagnosis on generic 255. The
Overflow text (ssh/startup_banner.rs:48-52) explicitly blames text even for a leading NUL and no text.
client/CONTRACT.md:565-567 R-D97SY requires an unmarked binary reply to get the forced-command explanation without shell
advice. Compare manager.rs:10135-10224,10229-10251 which separate overflow and forced replies without checking
classification when both apply. Preserve immediate termination at the byte cap but distinguish a binary prefix in the
published diagnosis and suppress the original overflow cause there. The setup probe already checks readability
separately at provisioning/backend.rs:2209-2211.

Suggested bucket: other, misleading guidance for an unusual unsupported login. Confidence: confirmed from source
conditional on both overflow and observed 255, no claim that the ordinary proxy hello alone exceeds the cap.

Possible coverage: R-D97SY and R-XTWEW accept inability to connect, explicitly require the binary diagnostic.
