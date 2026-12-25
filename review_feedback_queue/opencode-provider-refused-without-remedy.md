# A model from the user's own OpenCode provider is refused only at Launch, with no way on

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

OpenCode is often used with the user's own model provider, and names its models as provider/model. A user who types such
a name into the launcher's Model field sees it accepted, since the field's help invites custom model IDs. After Launch
they read 'OpenCode model "anthropic/..." names provider "anthropic"; only the opencode provider is supported'. This
sounds as if Farhelm cannot use their provider at all. It can: leaving Model blank starts OpenCode with whatever model
they configured there. The message does not say so.

## Details

Bucket: `other`. The launch is refused safely, and the workaround is simple once known.

`opencode_model_argument` (`crates/farhelm-helm/src/launches.rs:1580-1588`) refuses any provider prefix other than
`opencode`. The launcher stores the text as a custom ID (`crates/gui/farhelm-gui/src/launcher/model.rs:220-223`), and
its own checks before Launch do not look at the prefix. A few lines earlier the same helm file words another refusal
helpfully, telling the user to leave Model blank (the guard script from line 1552). With a blank Model, Farhelm passes
no model and OpenCode uses its own configuration (R-HZN54).

Verify: choose OpenCode, apply "anthropic/some-model" and follow it to `opencode_model_argument`.

Fix: refuse it under the Model field as soon as it is applied, and say what works, for example "Farhelm can only choose
OpenCode's own models here. Leave Model blank to use the model set in your OpenCode configuration."

Possible cover: R-DZD9X specifies that other providers are refused. It gives no reason, and does not say when or how the
user learns it. The docs page `website/src/content/docs/docs/agents/opencode.md:15-17` states the limit.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
