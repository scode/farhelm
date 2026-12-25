# Naming a host silently drops the sandbox of a template, and the agent manual leads there

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has a template that starts sessions in a sandbox, to keep the work away from their machine. They ask an agent to
start one. The agent follows its manual: give every create a retry key, and with a key also name a host. Naming a host
switches off the template's sandbox. The session starts directly on that machine. The command answers "created … on"
that machine, and the card shows an ordinary new session on a host. Neither says that a sandbox was asked for and
replaced.

## Details

`create_for_agent` takes the path for new environments only when no host is given
(`crates/farhelm-helm/src/agent_requests.rs:2154-2172`). Otherwise `resolve_with` clears the template's host, recipe and
target (`crates/farhelm-helm/src/agent_launch.rs:205-217`) and resolves an ordinary create. If the template has no
folder, the request is first refused for a missing `--cwd` or `--gh`, and adding one leads to the ordinary session.

The manual gives the general advice at `crates/farhelm/src/agent_instructions.rs:280-283`. The exception, "They take no
--host or --idempotency-key", comes some 25 lines later (307-310) and applies only to someone who knows that the
template targets a recipe. The agent cannot know that, because the template list leaves such templates out. With a key
and no host the refusal is clear (4499-4506), so only the recommended combination fails silently.

Fix: refuse `--host` with a template that targets a recipe and say to leave it out, or at least say on the card and in
the reply that the template's sandbox was replaced. State the exception beside the advice about keys. A refusal needs a
change to R-V8Z4G or R-RWJSJ.

Suggested bucket: `highest`, because the user chose isolation and gets a session with access to their machine. It is not
certain that this counts as a security consequence, since the card names the host and the usual approval and YOLO rules
still apply, so it is placed in the higher bucket. On a host that lets agents act without asking, there is no card.
Otherwise it is `high`.

Confidence: likely. The code path is confirmed from source. The premise is that an agent applies the general advice to
such a template.

Possible cover: R-V8Z4G (`CONTRACT/agent-cli-environments.md`) launches the environment "when the create names no
`--host`", and R-RWJSJ lets a flag win over a template. Both specify the precedence, and neither accepts that nobody is
told.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.

The approval card cannot show what happened, because the request sent to the window carries neither the template's name
nor a replaced target (`crates/farhelm-proto/src/approvals.rs:181-245`). Even without a named host, the card never says
which template was used. If the combination stays allowed, send the names of the templates and any target that was
replaced, and show them as facts, such as "From template: try-it" and "Not in a sandbox: the request names a host
instead". An older helm will not send them, so their absence must not be read as "no template". R-PQBQ7 lists what a
launch card shows and has no template in it.
