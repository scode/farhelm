# Custom permission flags pass ~ and $HOME literally, while the Wrapper prefix expands them

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In the launcher's Custom permission flags a user writes something like `--add-dir ~/lib`. In a terminal, `~` means their
home folder. Here it is passed to the agent as the character itself, so the agent looks for a folder named "~" and
either complains or silently works without the folder. The Wrapper prefix field in the same form does expand `~` and
variables, and says so. The flags field gives no hint that it is different.

## Details

Bucket: `other`. Writing the full path works, and in most cases the agent will probably report the wrong path.

`split_permission_flags` (`crates/farhelm-proto/src/launch.rs:1321`) handles quotes and spaces and leaves everything
else as typed. The helm puts the words into the command unchanged (`crates/farhelm-helm/src/launches.rs:660-672`),
quoted so that Bash does not expand them. The field's help
(`crates/gui/farhelm-gui/src/components/custom_flags.rs:72-73` and `permission/words.rs:76-79`) says nothing about it.
The Wrapper prefix help (`launcher/view/more_options.rs:149-152`) says "Quotes and shell expansions work normally".

Verify: pass `--add-dir ~/lib` through `split_permission_flags` and look at the resulting words.

Fix: add to the field's help "Write full paths: ~ and variables such as $HOME are passed as typed." A check that points
out a word starting with `~/` while the user types would catch the common case.

Possible cover: R-QTED7 says that the field evaluates no expansions. It gives no reason, and does not say that the user
need not know.

Confidence: confirmed from source for what is passed on. How each agent treats a literal `~` was not observed.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
