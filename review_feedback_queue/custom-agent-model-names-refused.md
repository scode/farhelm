# A custom agent cannot be given an ordinary model name such as gpt-5.5 or vendor/model

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm offers a Model field for agents the user registered themselves, and Settings shows the agent will be started
with `--model <model>`. The field accepts only lowercase letters, digits, hyphens and underscores. Most real model names
contain a dot, slash, colon or capital letter (gpt-5.5, vendor/model, qwen3:32b), so the name the user's program expects
is refused and Launch is blocked.

The user has to leave the model blank, or invent a short name and teach their own program to translate it. The launcher
and Settings suggest only the first.

## Details

Bucket: `other`. The refusal is immediate and states the character rule, and someone who registers an agent often has a
wrapper script already. One of five reviewers suggested `high`, because the field fails for its most natural input the
first time it is used.

`validate_model_or_effort` (`crates/farhelm-proto/src/custom_agents.rs:104-115`) allows `[a-z0-9_-]`, up to 256 bytes.
It is applied while typing (`crates/gui/farhelm-gui/src/launcher/view/choices.rs`, `custom_agent_fields`), at Launch
(`launcher/request.rs:432-445`), in templates (`templates/fields.rs:269-284` and `check_template_shape` in
`crates/farhelm-proto/src/launcher.rs`), and in the helm (`crates/farhelm-helm/src/launches.rs`, about 911). Built-in
agents allow more punctuation in model IDs (`LaunchHarness::validate_builtin_model_id` in
`crates/farhelm-proto/src/launch.rs`). The value reaches the agent as one separate argument, so these characters need no
quoting. A leading hyphen and Farhelm's placeholders would still have to be refused.

Settings, Custom agents previews " [--model <model>] [--effort <effort>]" (`settings/custom_agents.rs:991-1048`) without
the limit. The public page `website/src/content/docs/docs/agents/custom-agent-contract.md` states the pattern and says a
wrapper may map the value.

A smaller defect in the same check: the refusals from saving a template (`launcher.rs`, `check_stored_template_fields`
for the effort and `check_template_shape` for the model) return the bare reason. Saving from the command line therefore
says "use 1 to 256 lowercase letters..." without naming the model or the effort.

Verify: call the check with "gpt-5.5". Its unit test pins "effort.medium" and "FAST" as refused.

Fix: accept for the model what built-in agents accept, and name the field in the template refusals. This widens the
public custom agent contract, so the contract page and its changelog change too, and agents written for the narrower
pattern will see new values. The smaller fix is to say in the field's help and in Settings that a wrapper can map a
short name to the real one.

Possible cover: R-MNKMN (`CONTRACT/harness-custom.md`) and R-FFS9P (`CONTRACT/templates.md`) specify the pattern.
Neither gives a reason or calls the limitation accepted.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
