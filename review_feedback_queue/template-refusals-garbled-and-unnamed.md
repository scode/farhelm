# Messages about a refused template are garbled, use internal words and do not say what to change

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The sentence that explains why a template was refused is put together from pieces that do not fit. Users who combine a
folder template with a new sandbox read: Template "proj" was not applied: its folder a new environment starts in its
home directory. Others are "its agent type Bash and Zsh are shell session types. Choose one on the Agent tab." and "its
YOLO answer custom agents always run in YOLO mode".

When the template's host was removed or set up again, the message says that "its host names an install no host here
has". It does not say which host, or that the user should open the template and choose the host again, although a host
with the same name may be in the list. A missing recipe or container host reads "its host names a recipe that is
unavailable here" or "names a place that is unavailable here", again without a name. If the recipe list could not be
read at all, an existing recipe is reported the same way. Agents, permissions and tabs appear under internal names such
as "open_code", "smart_approve" and "the command launch kind".

## Details

`TemplateRefusal`'s `Display` (`crates/farhelm-proto/src/launcher.rs:912-920`) prints "Template ... was not applied: its
{field} {reason}", and its doc comment asks that the reason completes the sentence. The window shows the result
unchanged (`crates/gui/farhelm-gui/src/templates/apply.rs:312-319`,
`crates/gui/farhelm-gui/src/templates/dispatch.rs:408-441`).

Reasons in `crates/farhelm-proto/src/launcher.rs` that are sentences of their own: the retired container setting
(`:958`), the permission flags check (`:964-968`), `command_agent_refusal` (`:863`), `require_offered`, "select the
custom agent type first" (`:1045`), the first message's own check, the model and effort shape checks,
`CUSTOM_COMMAND_YOLO_REQUIRED` (`:850`) and the folder of a new environment (`:1356`). Only the wrapper prefix removes
its repeated name.

Reasons that leave out what the user needs: the host (`:1302`), the recipe (`:1330`, although its name is in scope) and
the container host (`:1336`). Reasons with internal words: the launch kind (`:1113`, `:1260`), and `harness_word`
(`:924`) and `wire_word` (`:1236`) for agents and permissions, although `display_name` exists. `apply_from_store`
(`crates/gui/farhelm-gui/src/templates/dispatch.rs:572`) turns an unreadable recipe list into an empty one, which
produces the false "recipe that is unavailable here" and drops the real error.

Fix: make each refusal a full sentence, or print "field: reason". Use display names and the tab names Agent and Command
in the window, and keep the command-line spelling for the command line. Name the recipe and the container host, call the
field what the editor calls it, and say what to do: "Open the template in Templates and choose its host", "Choose
Existing host under Runs on to use this template", "Switch to the Agent tab". Report an unreadable recipe list as such.
Naming the lost host would need its name stored with the template. `apply_tests.rs` pins several of these sentences.

Confidence: confirmed from source, not run. Suggested bucket: other; the refusals are correct and visible, and nothing
is lost. Possible cover: R-94924 requires that the refusal names the field, R-N5PTQ and R-43XN2 require the refusals
themselves, and none fixes these words. `agent-create-recipe-refusal-names-no-flag.md` is the same splice in
`farhelm agent create`. `trailing-grok-require-offered-leaks-cli-flag.md` covers the old Grok sentence.

When an effort, permission or wrapper is refused for want of an agent, the refusal itself is the problem; see
`effort-only-template-refused-without-agent.md`.

Source: the whole-product user-experience review of the commit above; source analysis only.
