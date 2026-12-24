# A mistyped recipe package name with a dot can install many unrelated packages

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a recipe lists a dotted package name that does not exist in the base, for example a wrong Python or library version,
the build does not stop with 'no such package'. The package manager treats the text as a search pattern and installs
everything whose name contains a match. The build can succeed and save an image full of packages the user never listed,
without the one they wanted, and with a larger disk need.

## Details

Bucket: `other`. Needs a typo or a name the chosen base lacks, and the damage is an image that can be rebuilt.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-direct-grid-3/l8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The filter is a possible match only if triage finds apt's fallback unverified. The apt-get
manual documents it, so the finding is kept; the premise is that the apt in the chosen base still has it.
(review_feedback_queue/FILTER.md, "Harm whose route is not established in shipped code")

Location: `crates/farhelm-proto/src/recipes.rs:743`.

`package_word_is_valid` (`crates/farhelm-proto/src/recipes.rs:730-759`) rightly allows '.' in a name, since real names
have it. packages() shell-quotes each word and runs 'apt-get -q -y ... install' with no lookup of the names first
(`crates/farhelm-helm/src/tensorlake/build_script.rs:148-176`); Tensorlake and Podman builds share it. apt-get(8),
install: 'If no package matches the given expression and the expression contains one of '.', '?' or '*' then it is
assumed to be a POSIX regular expression, and it is applied to all package names in the database. Any matches are then
installed (or removed). Note that matching is done by substring'. Shell quoting does not change that, and -y accepts the
resulting list. The doc on `package_word_is_valid` treats a word as one exact name, and nothing in the recipe rules read
(R-MV2BV to R-WVPRC, R-EB2EB) mentions patterns. A trailing hyphen, which means 'remove', is accepted too, so such a
word could also remove every match; the hyphen is a separate finding.

How to verify: read the two code locations and the manual paragraph; the retained build log would show apt's note about
selecting packages for a regex.

Fix: before installing, check that each name part exists exactly (for instance with apt-cache on the updated lists) and
fail the step naming the missing one, or turn the fallback off if the supported apt versions have an option for it. No
test covers a dotted name that is missing.

Confidence: likely. The code path is confirmed from source; the unverified premise is that the apt version in the chosen
base still has the fallback. The manual says it is deprecated since APT 2.0, removed from apt(8) and to be removed from
apt-get(8) in a future version.

Possible cover: none found.
