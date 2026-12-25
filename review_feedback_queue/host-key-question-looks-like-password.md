# Trusting a new host means typing "yes" into a hidden password field

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user adds a server their computer has never connected to. Farhelm shows SSH's text about the authenticity of the host
and its fingerprint, ending in "(yes/no/[fingerprint])?", above a field that shows dots, with Show, Cancel and Send. It
looks like a password prompt. Some users will type their password. Others type "y", which is not an accepted answer, and
see one dot. The same masking hides the digit typed for a menu such as "Passcode or option (1-3)".

## Details

Suggested bucket: `other`. It is common on first use and passable, because the question names the accepted words and
Show reveals the text.

Every question that is not a security-key notice gets a masked field (`crates/gui/farhelm-gui/src/sign_in_form.rs`,
about 42-49) and the same form with Send and Cancel. The question carries only the prompt and a notice flag
(`crates/farhelm-helm/src/ssh_sign_in.rs:725-741`), so the window is not told what kind of question it is. The
screenshot scene `sign_in_host_key` in `crates/gui/farhelm-gui/src/goldens/sign_in.rs`, about 88-99, shows exactly this
screen.

Fix: recognize SSH's host-key question by its fixed ending, say in one sentence what is being asked, and offer "Trust
this host" beside Cancel, sending "yes". Keep a field for a fingerprint if wanted. At the least, leave the field
unmasked for this question.

Confidence: confirmed from source for the form. What SSH does after an answer that is none of the accepted ones was not
checked.

Possible cover: R-D1FSJ (`CONTRACT/hosts-connection.md`) says the answer is masked until Show, gives no reason and does
not mention confirmations, so a fix touches that rule. R-REZPK lists the host-key confirmation among the questions.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
