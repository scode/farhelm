# Command-line launch refusals talk about the app's launcher and its Agent tab

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone types a natural but wrong pair of options, such as `--agent claude --yolo`. The refusal is written for the app's
launcher window: it mentions a launcher, a launch kind and an Agent tab. A command line has none of those. The option
that does what they wanted, `--permissions yolo`, is not mentioned. The same happens when an agent creates or edits a
template.

## Details

`flag_refusal` (`crates/farhelm-helm/src/agent_launch.rs:109-112`) puts the option's name before a reason written for
the app. The reasons are in `crates/farhelm-proto/src/launcher.rs`.

- `1108-1116` and `1255-1263`: "… applies to a command launch, and the launcher is on the agent launch kind", for
  `--yolo` or `--resume-command` with `--agent`, and the reverse for `--model` with `--command`.

- `864-875` (`command_agent_refusal`): "Bash and Zsh are shell session types. Choose one on the Agent tab." and "… runs
  only as an agent launch. Choose it on the Agent tab." This one is also used by the save check, so
  `farhelm agent template create` and `edit` answer with it. With the option's name in front it is not a sentence.

The help of `--yolo` does not say that it is for `--command` only. Tests pin the texts:
`refusals_name_the_template_or_flag_at_fault` (`agent_launch.rs:943-947`) and
`agent_template_writes_refuse_an_undeclarable_command_agent_before_any_card` (`agent_requests.rs:15034-15125`).

Fix: keep the shared checks and give the command line its own remedy per cause. Examples: "--yolo is for --command
launches; with --agent use --permissions yolo", and "leave out --command to start Bash itself". The missing option name
for a recipe or folder is `agent-create-recipe-refusal-names-no-flag.md`.

Suggested bucket: `other`, because the refusal is right and the caller can find the option in the help.

Confidence: confirmed from source.

Possible cover: R-64YSH and R-WKNSN say that a refusal names the option, as in the app. They do not ask for the app's
own words on a command line.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
