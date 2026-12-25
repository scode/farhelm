# Template names cannot contain a slash or a backslash

New and renamed template names refuse `/` and `\` as well as spaces (R-G1759, `CONTRACT/templates.md`), and Duplicate
replaces them with `-`. `using/launch-templates.mdx` says only that a name "cannot contain spaces".

What a user can trip over: a configuration import still accepts such a name, and an existing one keeps working, so the
rule shows up only when a template is created or renamed.
