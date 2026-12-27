#!/usr/bin/env python3
"""Execute fixed release checks and the independent UI tester in a prepared Mac guest.

Fixture setup owns permissions and authentication. This executor never grants
either: an approval request during a product check is an automation failure,
even when the tester exits successfully. Its process group belongs to this one
attempt, independently of Farhelm and its supervisor, so app updates cannot
terminate the test driver and a deadline cannot leave that driver running.
"""

import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import shutil
import subprocess
import time

from checkpoint_contract import (EffectFailure, old_session_side, require_old_session, relaunch_checks_app_only,
                                 fixed_operations, required_operations, require_remote_host_effect,
                                 reopen_quit_call, reopen_transition_ref, require_new_desktop_pids,
                                 require_reopen_transition)
import guest_inference
from window_geometry import FrameViolation, MissedToggle, calibrate, image_metadata, require_window_trace


MAX_INPUT = 1024 * 1024
MAX_LOG = 96 * 1024 * 1024
IDENTIFIER = re.compile(r'[a-z0-9][a-z0-9-]{0,100}')
UPGRADE_PASS = re.compile(r'upgrade-v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)')
RESULT_STATES = ('pass', 'fail', 'could-not-run', 'permission-block', 'automation-failure')
EXECUTOR_RECORDS = ('task.json', 'execution.json', 'events.jsonl', 'stderr.txt', 'result.json',
                    'model-result.json', 'prompt.txt', 'final.txt', 'executor-state.json', 'cancel.json',
                    'managed-failure.json', 'managed-operations.json', 'managed-bridge.json', 'managed-protocol.jsonl',
                    'observation-schema.json')
PRIVATE_NAME_PARTS = ('auth', 'token', 'credential', 'keychain')


class TesterError(RuntimeError):
    """An attempt cannot supply valid, unattended guest-native evidence."""


def native_args(settings, managed=None, overrides=None):
    """Use the official bundle's native provider rather than browser-only defaults.

CLI overrides leave the packaged plugin and global vendor configuration alone.
All paths refer to the guest; credentials never appear in subprocess argv.
Only nonsecret provider settings belong in overrides.
"""
    resources = Path(settings['desktop_app']) / 'Contents/Resources/cua_node'
    modules = resources / 'lib/node_modules'
    env = {
        'CUA_REPL_ENABLED_SURFACES': 'computer',
        'CUA_REPL_NODE_REPL_PATH': str(resources / 'bin/node_repl'),
        'NODE_REPL_NODE_PATH': str(resources / 'bin/node'),
        'NODE_REPL_NODE_MODULE_DIRS': str(modules),
        'NODE_REPL_TRUSTED_CODE_PATHS': f'{Path.home() / ".codex"}:{modules}',
        'NODE_REPL_TRUSTED_SERVICES': json.dumps({'sky': '@oai/sky/service'}, separators=(',', ':')),
    }
    values = {
        **(overrides or {}),
        'model_reasoning_effort': settings['effort'],
        'mcp_servers.cua_repl.command': str(resources / 'bin/node'),
        'mcp_servers.cua_repl.args': [str(modules / '@oai/cua-repl/bin/cua-repl.mjs')],
        **{'mcp_servers.cua_repl.env.' + key: value for key, value in env.items()},
    }
    if managed is not None:
        # Keep the same signed native runtime and environment. Only its stdio
        # entrypoint changes: one trusted bridge orders commands and UI calls.
        values.update({'mcp_servers.cua_repl.command': settings['python'],
                       'mcp_servers.cua_repl.args': [str(Path(__file__).with_name('guest_operations.py')),
                           '--task', str(managed / 'task.json'), '--output', str(managed)],
                       'mcp_servers.cua_repl.enabled_tools': ['brick_ui', 'brick_action'],
                       'mcp_servers.cua_repl.default_tools_approval_mode': 'approve',
                       'mcp_servers.cua_repl.tool_timeout_sec': 600,
                       'features.shell_tool': False, 'features.multi_agent': False,
                       'features.apps': False, 'features.plugins': False,
                       'web_search': 'disabled', 'approval_policy': 'never'})
    return [settings['codex'], *[part for key, value in values.items()
                                for part in ('-c', key + '=' + json.dumps(value))]]


def request(value):
    """Validate the task envelope before it can name guest files or start a process.

The host supplies release context, not arbitrary executor paths. Separate
attempt identifiers prevent a retry from overwriting its predecessor's files.
"""
    required = {'format', 'attempt', 'run_id', 'pass_id', 'check_id', 'gui',
                'timeout_seconds', 'settings', 'context', 'instructions'}
    if not isinstance(value, dict) or set(value) != required or type(value['format']) is not int or value['format'] != 1:
        raise TesterError('unsupported guest task envelope')
    for key in ('attempt', 'run_id', 'pass_id', 'check_id'):
        # Only the planner's stable-baseline pass names contain dots. Keep
        # attempt/run/check identifiers unchanged instead of widening every
        # filesystem component's grammar to accommodate one phase's names.
        identifier = value[key]
        valid = isinstance(identifier, str) and len(identifier) <= 101 and (
            IDENTIFIER.fullmatch(identifier) or (key == 'pass_id' and UPGRADE_PASS.fullmatch(identifier)))
        if not valid:
            raise TesterError('unsafe guest task identifier')
    if type(value['gui']) is not bool or type(value['timeout_seconds']) is not int:
        raise TesterError('task needs an explicit GUI boundary and integer deadline')
    if not 30 <= value['timeout_seconds'] <= 3600:
        raise TesterError('guest tester deadline must be 30..3600 seconds')
    settings = value['settings']
    if not isinstance(settings, dict) or set(settings) != {'codex', 'python', 'desktop_app', 'model', 'effort'}:
        raise TesterError('incomplete guest tester settings')
    for key in ('codex', 'python', 'desktop_app'):
        path = settings[key]
        if not isinstance(path, str) or not path.startswith('/') or '\x00' in path:
            raise TesterError('tester executables must use explicit guest absolute paths')
    if not isinstance(settings['model'], str) or not re.fullmatch(r'[a-zA-Z0-9][a-zA-Z0-9_.-]*', settings['model']):
        raise TesterError('unsafe tester model')
    if settings['effort'] not in ('low', 'medium', 'high'):
        raise TesterError('unsupported tester reasoning effort')
    if not isinstance(value['context'], dict) or not isinstance(value['instructions'], str):
        raise TesterError('task context and instructions are required')
    return value


def prompt(task):
    """Give a fresh tester the exact checkpoint contract without old transcript bulk.

Ordinary Farhelm confirmations are authorized product interactions, unlike
missing OS/CUA/authentication prerequisites. Keeping that distinction explicit
prevents an otherwise unattended test from inventing a manual approval pause.
"""
    identity = {key: task[key] for key in ('attempt', 'run_id', 'pass_id', 'check_id')}
    if task['context'].get('managed_operations'):
        return managed_prompt(task)
    return f'''You are the independent tester INSIDE a disposable macOS Tart guest.
This is an actual test, not fixture setup. Its fixture permissions, CLI installation,
authentication and guest-only authorization have already been prepared.
All needed ordinary product actions inside this disposable guest are authorized,
including Farhelm's "start YOLO session anyway" confirmations, workspace trust,
updater restart and local/remote supervisor upgrades specified by this checkpoint.
Never ask the maintainer to approve a test action. Do not select "don't ask again"
or change confirmation preferences merely to avoid a normal product confirmation.

Use ONLY genuine mcp cua_repl native APIs for every GUI action. First invocation
must use one documented entrypoint alone; inspect its returned documentation.
The native REPL is not a general Node shell: do not assume process or other
Node globals exist. Use guest command execution for independent process receipts.
Accessibility element indices belong to the snapshot that returned them. Before
each indexed action inspect the latest full state and identify its current target;
never reuse an index across a refresh or navigation. Verify the resulting state.
Never use host/Tart computer use, a browser backend, AppleScript, raw Sky, private
OS input APIs, shell UI automation, or product HTTP/DB manipulation. Command
execution is allowed only for published installer setup, signed-input verification,
explicit independent command/service/identity evidence and evidence serialization.
Remain independent of Farhelm: it may quit/restart during your task.
Never read authentication files, unrelated configuration or environment secrets.
Never grant OS/CUA permissions, log in, install the tester/runtime, weaken a policy,
or work around a tool refusal during this test. Such a block is a harness bug:
write status permission-block with its exact error and stop immediately.
Stop on the first actual product failure, unavailable prerequisite or model error.
Expected absence in a fresh fixture, or a source/output directory that this task
has not created yet, is a normal premise rather than a broken prerequisite.
Inspect such premises with structured existence probes or guarded command
branches. Interpret negative diagnostics against the checkpoint's contract;
a failed required operation or an unexpected missing prerequisite still stops.
Before searching source for product paths or behavior, enumerate actual files
under context source_checkout with rg --files or pathlib. Search only paths
observed in that inventory; never guess crate names or directories. A familiar
layout from another checkout is not evidence of this release's source layout.
An echoed prompt, CLI version, tool availability flag or clean process exit is not
proof of successful agent output. Inspect reactive field values before submission.

Task identity: {json.dumps(identity)}
Release/fixture context: {json.dumps(task['context'])}
Checkpoint instructions:
{task['instructions']}

Write result.json in the current evidence directory. It must contain exactly:
identity (the exact task identity object), status (pass/fail/could-not-run/permission-block/automation-failure),
detail (actual observed behavior, <=4000 characters), evidence (relative file paths
of retained command receipts and actual native images, at most 20), and continuity
(null or an object with before/after relative receipt filenames).
Nested files inside this attempt are allowed, such as old-signed-inputs/verification.json.
Each slash-separated path component must match [A-Za-z0-9][A-Za-z0-9_.-]*.
Never use absolute paths, dot components, spaces, plus signs or symlinks.
No component may equal any of these executor record names, in any letter case:
{json.dumps(EXECUTOR_RECORDS)}.
No component may start with native-capture-, in any letter case, and no path may
contain any of these substrings, in any letter case: {json.dumps(PRIVATE_NAME_PARTS)}.
Use a receipt name such as old-verification-command.json instead of a reserved
name such as old-signed-inputs/stderr.txt. Do not reference case-only aliases of
the same path; use the actual spelling consistently across evidence/continuity.
All referenced evidence together must be <=16 MiB; each file must be nonempty.
Use fail ONLY for an observed Farhelm product failure. Errors in your tester
scripts, evidence preparation or unsupported APIs are automation-failure, even
if a product observation succeeded before them. Missing product prerequisites
are could-not-run; OS/CUA/authentication refusals are permission-block.
For GUI checks request actual native screenshots of the important acceptance
states, including the final observed state. The executor saves up to ten recent
distinct native images that fit the evidence budget and adds them to accepted evidence.
Do not encode, serialize or write images yourself. Do not use btoa, Buffer or
image-saving helper scripts. Evidence may be empty when native images alone
satisfy this GUI checkpoint; keep command/continuity receipts where required.
Do not create or reference native-capture-* files; the executor owns those names.
Do not substitute desktop screencapture or retain auth/session tokens.
No result file may be overwritten from an earlier attempt. Final answer references
result.json. Finish within {task['timeout_seconds']} seconds; the executor enforces
the deadline and retains incomplete evidence. Do not claim unrun checks passed.
'''


def managed_prompt(task):
    """Limit the model to native UI decisions and a structured final observation.

Commands, filenames, result serialization and cross-step handoffs are harness
responsibilities. The fixed operation tool shares a failure gate with CUA, so
an ignored command failure cannot be followed by another native UI action.
"""
    # The task carries its exact recipe obligations. Requiring a staged file
    # read with shell tools disabled otherwise sends the model through Finder
    # Quick Look just to discover what it is supposed to test.
    required = required_operations(task['check_id'], task['pass_id'], task['context'].get('update_path'))
    return f'''You are the independent UI tester INSIDE a disposable Mac guest.
All ordinary product actions in this checkpoint are authorized, including
Farhelm confirmations, per-run workspace trust and the updater restart.
Never ask the maintainer a question or disable confirmation preferences.

Use brick_ui for single genuine native GUI operations and brick_action for
named fixed operations. Shell access is disabled. Do not write JavaScript, scripts,
files or result.json; the harness owns every command, receipt and image.
Use brick_action prior_receipts for earlier facts; do not guess earlier paths.
The first brick_ui call must be desktop/getState or an app bind; read its
returned documentation. The tool wraps the documented native APIs and accepts
positional args as JSON data. Native docs show JavaScript examples, but this
test exposes only structured single actions. Inspect full fresh AX state before indexed
actions and verify the visible result. Request native screenshots of acceptance
states; the executor retains the bytes. Do not encode or save images yourself.
Use native paste for exact text, and inspect the reactive value before any
submission. Do not browse fixture directories or recipe files through Finder;
this task contains its complete acceptance instructions.
No browser backend, host/Tart UI, AppleScript, private OS input or product
HTTP/DB manipulation. Never grant OS/CUA permissions or log in during this
test. Stop immediately on an operation error, tool refusal or permission prompt.
An explicit brick_action status not-ready is a successful read-only prerequisite
response, not an operation error. Follow its corrective instruction, then request
the sample after establishing the prerequisite. It supplies no receipt and does
not satisfy the checkpoint. Repeated deferrals are bounded by the bridge.
For the actual Restart to update button use brick_ui method restart with
coordinates from its fresh native menu image, never an AX index or ordinary
click. The harness clicks once and waits for the candidate process
before rebinding its UI; do not read the app during its process handoff.
The bridge blocks further actions after a failure; do not work around it.
An unavailable log before it appears is a structured observation, not a failed
command. Query readiness or state; never infer success from elapsed time.

Context: {json.dumps(task['context'])}
Checkpoint: {task['check_id']}
Required fixed operations (an unordered checklist, NOT execution order): {', '.join(sorted(required))}.
Follow the checkpoint instructions below for their order. In particular, observe
the captured old conversation before sampling its baseline terminal host.
{task['instructions']}

Return only JSON matching the supplied output schema: status and detail.
Use pass only after all declared actions and observations succeed; fail only
for actual Farhelm product failure, could-not-run for unavailable product
prerequisites, permission-block for OS/login refusals and automation-failure
for tester/tool errors. Describe actual observed behavior, not inferred success.
Retain the contract's native acceptance images before returning. For window-drag,
take only its ten named screenshots; the final dialog close needs a frame query,
not an eleventh image. Other GUI checkpoints need a final acceptance screenshot.
A CLI version or echoed prompt is not a genuine agent reply. The harness adds
task identity, command evidence, native captures and continuity receipts.
'''


def managed_result(task, root, value):
    """Accept a UI observation only with this checkpoint's machine-owned premises.

The native model cannot waive a failed operation, omit a required independent
receipt or pass a restart on installed bytes while the old process still runs.
Nor can it pass an old session that did not survive the upgrade (a new
launch generation, or a replaced terminal host or child), or one whose
Restart left no new generation and new terminal host behind.
Its original final reply remains separate from the enriched evidence record.
A failed or unavailable observation needs no fixed operation at all: the old
app failing to start an old session, say, is seen in the UI before any
receipt exists, and must import as that observation rather than as a harness
failure that would stop the pair's remaining P0 checks.
The window check also needs the native call history. Its verdict is
reconciled in validate_result once those calls have been validated.
"""
    failure = root / 'managed-failure.json'
    if failure.exists():
        raise TesterError('managed action failed: ' + json.loads(failure.read_text())['error'])
    if not isinstance(value, dict) or set(value) != {'status', 'detail'}:
        raise TesterError('managed tester final observation has the wrong shape')
    operations = root / 'managed-operations.json'
    if operations.is_file():
        record = json.loads(operations.read_text())
    elif value['status'] in ('fail', 'could-not-run', 'permission-block'):
        record = {'completed': [], 'receipts': [], 'observations': {}, 'continuity': None}
    else:
        raise TesterError('managed tester retained no operation receipts')
    expected = required_operations(task['check_id'], task['pass_id'], task['context'].get('update_path'))
    identity = {key: task[key] for key in ('attempt', 'run_id', 'pass_id', 'check_id')}
    if value['status'] == 'pass':
        missing = expected - set(record['completed'])
        if missing:
            raise TesterError('managed checkpoint omitted operations: ' + ', '.join(sorted(missing)))
        if task['check_id'] in ('remote-host-remove', 'remote-host-uninstall'):
            try:
                require_remote_host_effect(task['check_id'], record['observations']['remote_host_before'],
                                           record['observations']['remote_host_after'], task['pass_id'])
            except EffectFailure as error:
                # From a valid start the snapshots show what the menu action
                # did to the host, so a contradiction is the product's failure,
                # whatever the UI looked like; the reply stays in final.txt.
                value = {'status': 'fail', 'detail': ('The independent SSH snapshots contradict the claimed pass: '
                                                      + str(error) + '. ' + value['detail'])[:4000]}
            except (RuntimeError, KeyError, TypeError, ValueError) as error:
                raise TesterError('managed remote host effect premise failed: ' + str(error)) from error
        if task['check_id'] in ('install', 'update-discovery'):
            versions = (record['observations']['install_candidate']['versions']
                        if task['check_id'] == 'install' else record['observations']['versions'])
            version = task['context']['candidate'].removeprefix('v')
            if (versions['installed'] != version or versions['bundle'] != version
                    or versions.get('cli', {}).get('stdout', '').strip() != 'farhelm ' + version):
                raise TesterError('managed installation-version premise was not established')
        if task['check_id'] in ('app-start', 'old-fixture', 'old-sessions', 'seed-state', 'update-relaunch',
                                'local-supervisor-upgrade', 'local-supervisor-agent', 'reopen'):
            versions = record['observations']['versions']
            tag = (task['context']['previous'] if task['check_id'] in ('old-fixture', 'old-sessions', 'seed-state')
                   else task['context']['candidate'])
            version = tag.removeprefix('v')
            # The P0 relaunches leave the supervisor's version to the
            # installer pair's own checkpoint (`relaunch_checks_app_only`).
            supervisor = not (task['check_id'] == 'update-relaunch' and relaunch_checks_app_only(task))
            if (versions['installed'] != version or versions['bundle'] != version
                    or not versions['desktop_running']
                    or (supervisor and version not in versions['running_versions'])
                    or versions.get('cli', {}).get('stdout', '').strip() != 'farhelm ' + version):
                raise TesterError('managed running-version premise was not established')
            if not supervisor:
                # Without the candidate supervisor as a stand-in, only the owned
                # restart's own receipt shows the app restarted: installed
                # candidate files beside the old, still-running app would
                # otherwise pass. The final observation must be that new app.
                try:
                    name = next(item for item in record['receipts'] if item.endswith('-restart-transition.json'))
                    transition = json.loads((root / 'work' / name).read_text())
                    require_new_desktop_pids(transition['before']['desktop_pids'], transition['after']['desktop_pids'],
                                             versions['desktop_pids'])
                except (StopIteration, OSError, ValueError, KeyError, TypeError) as error:
                    raise TesterError('managed relaunch premise needs the owned restart transition to a new app') from error
            if task['check_id'] == 'reopen':
                try:
                    refs = record['continuity']
                    selected = [reopen_transition_ref(record['receipts']), refs['before'], refs['after']]
                    transition, before, after = [
                        json.loads(evidence_file(root / 'work', ref).read_bytes()) for ref in selected]
                    require_reopen_transition(transition, identity, before, after)
                    require_new_desktop_pids(transition['before']['desktop_pids'], transition['launched_desktop_pids'],
                                             versions['desktop_pids'])
                except (OSError, ValueError, KeyError, TypeError, TesterError) as error:
                    raise TesterError('managed reopen premise failed: ' + str(error)) from error
        if task['check_id'] in ('codex-conversation', 'seed-state', 'codex-resume'):
            state = record['observations']['inspect_state']
            sessions = state.get('supervisor.db', {}).get('sessions', [])
            captured = [row for row in sessions if row.get('captured_conversation')]
            if len(captured) < len(task['context'].get('agents', ['codex'])):
                raise TesterError('managed conversation capture premise was not established')
        if task['check_id'] == 'old-sessions':
            # One old session per host, captured (the old app offers Restart
            # only then): the later old-session checks compare against it.
            for operation in ('inspect_state', 'remote_inspect_state'):
                sessions = record['observations'][operation].get('supervisor.db', {}).get('sessions', [])
                if len(sessions) != 1 or not sessions[0].get('captured_conversation'):
                    raise TesterError('managed old-session capture premise was not established')
        side = old_session_side(task['check_id'])
        if side is not None:
            try:
                require_old_session(record['observations'], side)
            except (ValueError, KeyError, TypeError) as error:
                raise TesterError('managed old-session premise failed: ' + str(error)) from error
    return {'identity': identity, **value, 'evidence': record['receipts'], 'continuity': record['continuity']}


def execution_calls(task, events):
    """Distinguish fixed execution from native-model provenance without weakening either.

Historical command checks may still carry real model events. New fixed events
are accepted only for whitelisted non-GUI tasks, with exact identity, operation
order and terminal completion. They can never establish native input or images.
"""
    if not any(row.get('type', '').startswith('fixed.') for row in events):
        return native_events(events)
    selected = fixed_operations(task)
    identity = {key: task[key] for key in ('attempt', 'run_id', 'pass_id', 'check_id')}
    if selected is None or len(events) != len(selected) + 1:
        raise TesterError('fixed execution is not complete or applicable to this checkpoint')
    for operation, row in zip(selected, events):
        if (set(row) != {'type', 'identity', 'operation', 'receipt'}
                or row['type'] != 'fixed.operation.completed' or row['identity'] != identity
                or row['operation'] != operation or not isinstance(row['receipt'], str)
                or not re.fullmatch(r'managed-[0-9]{3}-[a-z-]+\.json', row['receipt'])):
            raise TesterError('fixed execution operation differs from the claimed task')
    if events[-1] != {'type': 'fixed.execution.completed', 'identity': identity}:
        raise TesterError('fixed execution did not complete')
    return []


def routing_fallback(events):
    """Recognize the CLI's startup retries only when it explicitly switched to HTTPS.

The CLI emits these diagnostics as errors before executing a single tool.
Missing retries, a different warning, a second turn or a missing completion
leave the errors fatal. The caller still checks actual tool results.
"""
    if (len(events) < 9 or events[0].get('type') != 'thread.started'
            or events[1].get('type') != 'turn.started' or events[-1].get('type') != 'turn.completed'):
        return False
    retries = [{'type': 'error', 'message': f'Reconnecting... {n}/5 (workspace routing discovery timed out)'}
               for n in range(2, 6)]
    warning = {'id': 'item_0', 'type': 'error', 'severity': 'warning',
               'message': 'Falling back from WebSockets to HTTPS transport. workspace routing discovery timed out'}
    if events[2:6] != retries or events[6] != {'type': 'item.completed', 'item': warning}:
        return False
    # Don't let a completed turn hide a second interrupted request. The
    # managed CLI reports an exec wrapper and the individual MCP calls.
    pending = {}
    for row in events[7:-1]:
        item = row.get('item', {})
        kind, key = item.get('type'), item.get('id')
        if row.get('type') == 'item.completed' and kind == 'agent_message':
            continue
        if (kind not in ('tool_call', 'mcp_tool_call') or not key or item.get('error')
                or (kind == 'tool_call' and item.get('tool') != 'exec')):
            return False
        call = (kind, item.get('tool'), item.get('server'), item.get('arguments'))
        if row.get('type') == 'item.started' and key not in pending:
            pending[key] = call
        elif row.get('type') != 'item.completed' or pending.pop(key, None) != call:
            return False
    return not pending


def native_events(events):
    """Require actual native tool execution and reject refused/failed UI operations.

This checks execution provenance, not image semantics. The operator still
judges the retained screenshots and observation. It deliberately ignores the
word 'permission' in ordinary tool documentation and product confirmation text.
Fixed command operations share this server's failure boundary, but only actual
provider-backed UI responses can contribute image provenance or native-call counts.
"""
    calls = []
    completed = False
    recovered = routing_fallback(events)
    for row in events[7:] if recovered else events:
        if row.get('type') in ('error', 'turn.failed'):
            raise TesterError('model turn failed; inspect retained private event log')
        if row.get('type') == 'turn.completed':
            completed = True
        item = row.get('item', {})
        if row.get('type') != 'item.completed' or item.get('type') != 'mcp_tool_call':
            continue
        if item.get('server') != 'cua_repl' or item.get('tool') not in ('js', 'js_reset', 'brick_ui', 'brick_action'):
            raise TesterError('GUI task used an unexpected MCP backend')
        result = item.get('result') or {}
        if item.get('status') != 'completed' or item.get('error') or result.get('isError') or result.get('is_error'):
            raise TesterError('native computer-use operation failed or was refused')
        if item.get('tool') in ('js', 'brick_ui'):
            calls.append(item)
    if not completed:
        raise TesterError('tester turn did not complete')
    if recovered and not calls:
        raise TesterError('HTTPS fallback did not produce native calls')
    return calls


def native_image_digests(events):
    """Bind an image file to bytes returned by actual native CUA, not a fabricated PNG.

The event stream can establish capture provenance without knowing whether the
pixels prove the claimed product behavior. That interpretation stays explicit
in the observation and independent evaluation.
"""
    digests = set()
    for call in native_events(events):
        for value in (call.get('result') or {}).get('content', []):
            if value.get('type') == 'image':
                encoded = value.get('data', '')
                if not isinstance(encoded, str) or len(encoded) > 24 * 1024 * 1024:
                    raise TesterError('native image exceeds the evidence bound')
                digests.add(hashlib.sha256(base64.b64decode(encoded, validate=True)).hexdigest())
    return digests


def evidence_file(directory, reference):
    """Resolve only selected regular files inside this attempt's working tree.

Signed-input verification naturally creates subdirectories. Supporting those
paths avoids requiring model-written copy helpers, while every component still
belongs to this attempt: no traversal, symlink directories, credentials or
executor records may cross the private export boundary.
"""
    if (not isinstance(reference, str)
            or not re.fullmatch(r'[a-zA-Z0-9][a-zA-Z0-9_.-]*(/[a-zA-Z0-9][a-zA-Z0-9_.-]*)*', reference)):
        raise TesterError('evidence must name a file in this attempt only')
    if any(word in reference.lower() for word in PRIVATE_NAME_PARTS):
        raise TesterError('authentication stores cannot be evidence')
    relative = Path(reference)
    # macOS fixtures commonly use a case-insensitive volume; spelling alone
    # must not allow a directory to alias one of the executor's metadata files.
    if any(component.lower() in EXECUTOR_RECORDS for component in relative.parts):
        raise TesterError('model evidence cannot replace executor records')
    root = Path(directory).resolve()
    path = root
    for component in relative.parts:
        path = path / component
        if path.is_symlink():
            raise TesterError('evidence file is missing or escapes the attempt')
    if not path.is_file() or not path.resolve().is_relative_to(root):
        raise TesterError('evidence file is missing or escapes the attempt')
    if not 0 < path.stat().st_size <= 16 * 1024 * 1024:
        raise TesterError('evidence file is empty or over 16 MiB')
    return path


def validate_observation(task, value, directory, allow_empty=False):
    """Fence task identity and export-safe files independently of turn completion.

A zero exit cannot make a permission pause, absent image or stale result pass.
Only files belonging to this attempt may be returned; symlink escapes and
authentication-store names are rejected before collection.
"""
    keys = {'identity', 'status', 'detail', 'evidence', 'continuity'}
    identity = {key: task[key] for key in ('attempt', 'run_id', 'pass_id', 'check_id')}
    if not isinstance(value, dict) or set(value) != keys or value['identity'] != identity:
        raise TesterError('missing or mismatched tester result identity')
    if value['status'] not in RESULT_STATES:
        raise TesterError('unsupported tester verdict')
    if not isinstance(value['detail'], str) or not value['detail'].strip() or len(value['detail']) > 4000:
        raise TesterError('tester observation is absent or exceeds its bound')
    references = value['evidence']
    if (not isinstance(references, list) or len(references) > 20
            or (not references and value['status'] == 'pass' and not allow_empty)):
        raise TesterError('tester needs a bounded nonempty evidence list')
    if value['continuity'] is not None:
        if not isinstance(value['continuity'], dict) or set(value['continuity']) != {'before', 'after'}:
            raise TesterError('invalid continuity references')
        references = references + list(value['continuity'].values())
    total = 0
    spellings = {}
    for ref in references:
        if isinstance(ref, str):
            canonical = ref.lower()
            if canonical in spellings and spellings[canonical] != ref:
                raise TesterError('evidence paths cannot use case aliases')
            spellings[canonical] = ref
        path = evidence_file(directory, ref)
        total += path.stat().st_size
    if total > 16 * 1024 * 1024:
        raise TesterError('attempt evidence exceeds the aggregate export bound')
    return value


def retain_native_captures(task, value, directory, events):
    """Persist tool-returned image bytes without asking the model to encode them.

Image serialization is executor work: unsupported model-side encoding APIs
must not invalidate an otherwise useful product observation. Within the
reference and byte budgets ordinary checks keep the latest ten distinct
captures. Window-drag preserves the first ten separate image occurrences
because cropped window pixels can be identical at different measured positions. Failed
turns may retain earlier successful captures as diagnostics, but this helper
cannot grant native completion or a product pass.
"""
    value = validate_observation(task, value, directory, allow_empty=True)
    references = value['evidence'] + list((value['continuity'] or {}).values())
    if any(component.lower().startswith('native-capture-') for ref in references for component in Path(ref).parts):
        raise TesterError('native capture filenames belong to the executor')
    captures = {}
    for row in events:
        item = row.get('item', {})
        result = item.get('result') or {}
        if (row.get('type') != 'item.completed' or item.get('type') != 'mcp_tool_call'
                or item.get('server') != 'cua_repl' or item.get('tool') not in ('js', 'brick_ui')
                or item.get('status') != 'completed' or item.get('error')
                or result.get('isError') or result.get('is_error')):
            continue
        for content in result.get('content', []):
            if content.get('type') != 'image':
                continue
            encoded = content.get('data', '')
            if not isinstance(encoded, str) or len(encoded) > 24 * 1024 * 1024:
                raise TesterError('native image exceeds the evidence bound')
            data = base64.b64decode(encoded, validate=True)
            digest = hashlib.sha256(data).hexdigest()
            if task['check_id'] == 'window-drag':
                # Later Finder diagnostics mustn't displace S1 from the export.
                if len(captures) < 10:
                    captures[f'{len(captures)}:{digest}'] = data
            else:
                captures.pop(digest, None)
                captures[digest] = data
    available = min(10, 20 - len(value['evidence']))
    root = Path(directory)
    references = value['evidence'] + list((value['continuity'] or {}).values())
    total = sum((root / ref).stat().st_size for ref in references)
    selected = []
    # Favor recent acceptance states without allowing an earlier large capture
    # to discard all useful diagnostics. The pass gate still requires an actual
    # image if no screenshot fits alongside the checkpoint's command receipts.
    for data in reversed(list(captures.values())):
        if len(selected) == available:
            break
        if total + len(data) <= 16 * 1024 * 1024:
            selected.append(data)
            total += len(data)
    selected.reverse()
    retained = list(value['evidence'])
    for index, data in enumerate(selected, 1):
        extension = 'png' if data.startswith(b'\x89PNG\r\n\x1a\n') else 'jpg' if data.startswith(b'\xff\xd8') else 'bin'
        name = f'native-capture-{index:03d}.{extension}'
        with (root / name).open('xb') as stream:
            os.chmod(root / name, 0o600)
            stream.write(data)
        retained.append(name)
    return dict(value, evidence=retained)


def window_images(events, *, allow_diagnostics):
    """Bind each acceptance crop to the requested app and preceding gesture.

    S2 and S3 follow drags. S4 through S7 each follow one double-click,
    including one that left the window exactly where it was. The tester
    still has to attest to the actual targets and visible control states.
    """
    images = []
    gestures = []
    # native_events has checked completion and tool errors. Keep fixed
    # operations here too. Measuring S4 after the next double-click can
    # make two successful toggles look like misses.
    measured = True
    for event in events:
        call = event.get('item', {})
        if event['type'] != 'item.completed' or call.get('type') != 'mcp_tool_call':
            continue
        if call['tool'] == 'brick_action':
            if call['arguments'] == {'operation': 'window_frame'}:
                measured = True
            continue
        if call['tool'] != 'brick_ui':
            continue
        if len(images) == 10 and measured and allow_diagnostics:
            break
        args = call['arguments']
        if not measured and args['method'] in ('click', 'drag', 'getScreenshot', 'getAXStateAndScreenshot'):
            raise RuntimeError('window frame was not measured before the next action')
        if args['target'] == 'farhelm' and 1 <= len(images) <= 6:
            if args['method'] == 'drag':
                gestures.append('drag')
            elif args['method'] == 'click' and any(
                    isinstance(arg, dict) and arg.get('clickCount') == 2 for arg in args['args']):
                gestures.append('double-click')
        for block in (call.get('result') or {}).get('content', []):
            if block['type'] != 'image':
                continue
            if args['target'] != 'farhelm' or args['method'] not in ('getScreenshot', 'getAXStateAndScreenshot'):
                raise RuntimeError('window capture did not come from Farhelm')
            if 1 <= len(images) <= 6 and gestures != (['drag'] if len(images) < 3 else ['double-click']):
                raise RuntimeError('window capture lacks its title-bar gesture')
            gestures.clear()
            images.append(image_metadata(block, len(images) + 1))
            measured = False
    if len(images) != 10 or not measured:
        raise RuntimeError('window check requires exactly ten native image observations')
    return images


def window_result(value, root, events):
    """Judge geometry only after binding S1..S10 to this attempt's native calls.

    A repeated crop is normal after a move. Match by occurrence as well as
    content so a repeated frame query cannot stand in for a new screenshot.
    Finder delivery is the tester's observation. It can explain a single
    missed toggle, but cannot overrule a measured frame violation.
    """
    try:
        name = 'managed-window-frames.json'
        if name not in value['evidence']:
            raise RuntimeError('missing window trace receipt')
        trace = json.loads((root / name).read_text())
        if type(trace['format']) is not int or trace['format'] != 1 or not isinstance(trace['observations'], list):
            raise RuntimeError('invalid window trace')
        diagnostics = value['status'] == 'could-not-run'
        images = window_images(events, allow_diagnostics=diagnostics)
        previous = 0
        history = []
        for row in trace['observations']:
            if row['target'] == 'finder':
                continue
            observation = row['observation']
            image = observation['image']
            if (diagnostics and previous == 10 and image is not None
                    and type(image['sequence']) is int and image['sequence'] > 10):
                # A later screenshot isn't an eleventh acceptance state.
                # Still check the window identity and stationary controls.
                observation = dict(observation, image=None)
                image = None
            history.append(dict(row, observation=observation))
            if image is None:
                continue
            sequence = image['sequence']
            if (row['target'] != 'farhelm' or type(sequence) is not int or not 1 <= sequence <= 10
                    or sequence < previous or image != images[sequence - 1]):
                raise RuntimeError('window image does not match the native event stream')
            # The first measurement after an image sets its scale. Later
            # frame-only queries still refer to that same crop.
            if sequence != previous and observation['image_scale'] != calibrate(observation['frame'], image):
                raise RuntimeError('invalid window image scale')
            previous = sequence
        require_window_trace(history)
    except (FrameViolation, MissedToggle) as error:
        if isinstance(error, MissedToggle) and value['status'] == 'could-not-run':
            return value
        detail = 'Measured window failure: ' + str(error) + '. ' + value['detail']
        return dict(value, status='fail', detail=detail[:4000])
    except (OSError, ValueError, RuntimeError, TypeError, KeyError, ArithmeticError) as error:
        # A partial trace, lost gesture or bad receipt can't establish a
        # product failure. None can support a pass either.
        if value['status'] == 'pass':
            raise TesterError('managed window measurement premise failed: ' + str(error)) from error
    return value


def validate_result(task, value, directory, events):
    """A pass needs its selected execution provenance, beyond export-safe observations.

Native GUI tasks require a completed model stream and actual tool images;
fixed command tasks require their exact operation/completion stream. Failure
diagnostics use the structural validator separately, so losing completion does
not discard an otherwise safe screenshot or failure receipt.
"""
    value = validate_observation(task, value, directory)
    root = Path(directory).resolve()
    calls = execution_calls(task, events)
    if task['context'].get('managed_operations') and any(call.get('tool') != 'brick_ui' for call in calls):
        raise TesterError('managed test used executable UI code instead of structured native actions')
    if (value['status'] == 'pass' and task['context'].get('managed_operations')
            and task['check_id'] == 'update-relaunch' and not any(
                call.get('arguments', {}).get('method') == 'restart' for call in calls)):
        raise TesterError('managed update did not use the owned native restart transition')
    if (value['status'] == 'pass' and task['check_id'] == 'reopen'
            and not any(reopen_quit_call(call) for call in calls)):
        raise TesterError('reopen did not use the structured native Quit action')
    if (value['status'] in ('pass', 'could-not-run') and task['context'].get('managed_operations')
            and task['check_id'] == 'window-drag'):
        value = window_result(value, root, events)
    if value['status'] == 'pass' and task['gui'] and not calls:
        raise TesterError('passing GUI check has no actual native CUA calls')
    if value['status'] == 'pass' and task['gui']:
        images = native_image_digests(events)
        if not any(hashlib.sha256((root / ref).read_bytes()).hexdigest() in images for ref in value['evidence']):
            raise TesterError('GUI evidence does not contain an actual native tool-returned image')
    return value


def stop_owned_group(process):
    """Reap only this attempt's isolated child group on timeout or cancellation.

The executor retains the Popen handle, not a persisted numeric PID. Reaping
waits before returning so teardown cannot race a still-running tester.
"""
    # The leader may exit while its MCP children remain. Keep its unreaped
    # identity until group termination, including the normal completion path.
    child_exited(process)  # ECHILD refuses signals if another waiter stole ownership.
    try:
        signal_owned_group(process, signal.SIGTERM)
        deadline = time.monotonic() + 5
        while not child_exited(process) and time.monotonic() < deadline:
            time.sleep(0.05)
        # Kill any remaining MCP descendants while the leader's identity is
        # still reserved by WNOWAIT. Waiting first permits numeric PID reuse.
        signal_owned_group(process, signal.SIGKILL)
        deadline = time.monotonic() + 5
        while group_live(process.pid):
            if time.monotonic() >= deadline:
                raise TesterError('owned tester group still has live members after termination')
            time.sleep(0.05)
    finally:
        process.wait(timeout=5)


def group_live(group):
    """Inspect only process identifiers/state while the unreaped leader pins its group.

Darwin can return EPERM when killpg targets an all-zombie group. A successful
bounded process-table read distinguishes that case from a real signal denial;
absence of output or a failed ps command must never establish cleanup.
"""
    table = subprocess.run(['/bin/ps', '-axo', 'pid=,pgid=,stat='], check=True,
                           capture_output=True, timeout=5).stdout
    if not table or len(table) > 1024 * 1024:
        raise TesterError('process-group observation is absent or exceeds its bound')
    for row in table.decode().splitlines():
        parts = row.split()
        if len(parts) != 3:
            raise TesterError('malformed process-group observation')
        if int(parts[1]) == group and not parts[2].startswith('Z'):
            return True
    return False


def signal_owned_group(process, signum):
    """Ignore Darwin's zombie-only refusal, but propagate denial for any live peer."""
    try:
        os.killpg(process.pid, signum)
    except ProcessLookupError:
        pass
    except PermissionError:
        if group_live(process.pid):
            raise


def child_exited(process):
    """Observe exit without releasing the process identity used for group teardown.

Popen.poll() reaps the leader. WNOWAIT keeps that identity owned until every
termination signal has been sent, so a descendant cannot outlive its attempt
and a recycled group identifier cannot receive the attempt's cleanup signal.
"""
    return os.waitid(os.P_PID, process.pid, os.WEXITED | os.WNOHANG | os.WNOWAIT) is not None


def export_attempt(root, summary):
    """Collect only executor records and validated result references.

The model's working directory is not an export boundary: it may contain scratch
trees, unrelated files or unsafe symlinks. Failure exports intentionally omit
unvalidated model-created artifacts. All exported bytes remain private.
"""
    destination = root / 'export'
    destination.mkdir(mode=0o700)
    names = {'task.json', 'execution.json', 'events.jsonl', 'stderr.txt', 'model-result.json'}
    managed_records = {'managed-failure.json', 'managed-operations.json', 'managed-bridge.json', 'managed-protocol.jsonl',
                       'observation-schema.json', 'final.txt'}
    names.update(name for name in managed_records if (root / name).is_file())
    if summary['status'] != 'automation-failure':
        names.add('result.json')
        names.update(summary['result']['evidence'])
        names.update((summary['result']['continuity'] or {}).values())
    elif summary.get('unverified_result'):
        names.add('result.json')
        names.update(summary['unverified_result']['evidence'])
        names.update((summary['unverified_result']['continuity'] or {}).values())
    for name in names:
        metadata = name in ('task.json', 'execution.json', 'events.jsonl', 'stderr.txt', 'model-result.json') or name in managed_records
        source = (root if metadata or (name == 'result.json' and (root / name).is_file()) else root / 'work') / name
        if not metadata and name != 'result.json':
            source = evidence_file(root / 'work', name)
        if source.is_symlink() or not source.is_file():
            continue
        # Oversized diagnostics stay inside the guest. Export their size and
        # the failure summary rather than an archive our importer cannot read.
        limit = MAX_LOG if name in ('events.jsonl', 'stderr.txt') else 16 * 1024 * 1024
        if source.stat().st_size > limit:
            continue
        target = destination / name
        # Create only the selected file's parents, privately. Never copy its
        # neighboring scratch files or the whole signed-input directory.
        parent = destination
        for component in Path(name).parts[:-1]:
            parent = parent / component
            parent.mkdir(mode=0o700, exist_ok=True)
        with source.open('rb') as stream, target.open('xb') as output:
            shutil.copyfileobj(stream, output)
        target.chmod(0o600)


def failure_observation(task, raw, work, events_path, logs_bounded):
    """Preserve safe observations even when interruption leaves a partial event row.

This is diagnostic salvage, never successful execution validation. A complete
command receipt remains useful when the last JSONL write was interrupted or
automatic image retention failed; neither case may erase the model's original
product-failure claim. The normal success path still parses every row strictly.
"""
    value = json.loads(raw)
    if isinstance(value, dict) and isinstance(value.get('evidence'), list):
        # The raw model record remains unchanged in metadata, but a diagnostic
        # fallback must never export model-made files under executor image names.
        value = dict(value, evidence=[ref for ref in value['evidence']
                                     if not isinstance(ref, str) or not any(
                                         component.lower().startswith('native-capture-') for component in Path(ref).parts)])
        continuity = value.get('continuity')
        if isinstance(continuity, dict) and any(isinstance(ref, str) and any(
                component.lower().startswith('native-capture-') for component in Path(ref).parts)
                for ref in continuity.values()):
            value['continuity'] = None
    value = validate_observation(task, value, work, allow_empty=True)
    if not logs_bounded:
        return value
    events = []
    try:
        lines = events_path.read_bytes().splitlines()
    except OSError:
        return value
    for line in lines:
        try:
            row = json.loads(line)
            if isinstance(row, dict):
                events.append(row)
        except ValueError:
            # Only diagnostics may ignore a damaged row. No salvaged event
            # stream is used to establish native completion or a product pass.
            continue
    try:
        return retain_native_captures(task, value, work, events)
    except (OSError, ValueError, RuntimeError, TypeError, AttributeError):
        return value


def managed_failure_claim(task, final):
    """Recover a bounded failure reply even when the child exited before normal import."""
    try:
        if final.is_symlink() or not final.is_file():
            return None
        with final.open('rb') as stream:
            raw = stream.read(MAX_INPUT + 1)
        if len(raw) > MAX_INPUT:
            return None
        reported = json.loads(raw)
    except (OSError, ValueError):
        return None
    if (not isinstance(reported, dict) or set(reported) != {'status', 'detail'}
            or reported['status'] not in ('permission-block', 'fail')
            or not isinstance(reported['detail'], str) or not 0 < len(reported['detail'].strip()) <= 4000):
        return None
    return {'identity': {key: task[key] for key in ('attempt', 'run_id', 'pass_id', 'check_id')},
            'status': reported['status'], 'detail': reported['detail'].strip(),
            'evidence': [], 'continuity': None}


def run(task, directory, spawner=subprocess.Popen, clock=time.monotonic, pause=time.sleep):
    """Execute one bounded, owned child and retain success and failure records.

GUI tasks use fresh turns rather than a release-long model context; whitelisted
command tasks run directly without a model or native provider. The attempt directory
is exclusive and logs are private; a hard size/deadline boundary covers vendor
silence as well as verbose tool output. Neither runner environment nor parent
authentication configuration is changed.
"""
    task = request(task)
    if not hasattr(os, 'waitid') or not hasattr(os, 'WNOWAIT'):
        raise TesterError('guest executor requires Python with waitid/WNOWAIT before any child starts')
    root = Path(directory)
    root.mkdir(mode=0o700, parents=False)
    work = root / 'work'
    work.mkdir(mode=0o700)
    (root / 'task.json').write_text(json.dumps(task, indent=2) + '\n')
    (root / 'prompt.txt').write_text(prompt(task))
    state = root.parent / 'executor-state.json'
    state.write_text(json.dumps({'attempt': task['attempt'], 'phase': 'running'}))
    managed = task['context'].get('managed_operations', False)
    # Native CUA needs the disposable guest's unattended execution mode. A
    # read-only Codex sandbox instead generates nested approval requests which
    # policy=never declines. Isolation is the owned guest, while disabled shell
    # tools and the serial fixed-operation bridge prevent accidental scripts.
    options = ['--ignore-user-config', '-s', 'danger-full-access'] if managed else ['--yolo']
    if managed:
        schema = {'type': 'object', 'properties': {'status': {'type': 'string', 'enum': list(RESULT_STATES)},
                  'detail': {'type': 'string'}}, 'required': ['status', 'detail'], 'additionalProperties': False}
        (root / 'observation-schema.json').write_text(json.dumps(schema))
        options += ['--output-schema', str(root / 'observation-schema.json')]
    process = None
    cleanup_ok = False
    try:
        child_env = None
        if fixed_operations(task) is not None:
            argv = [task['settings']['python'], str(Path(__file__).with_name('guest_operations.py')),
                    '--fixed', '--task', str(root / 'task.json'), '--output', str(root)]
        else:
            # Only managed turns ignore the guest defaults. Rebuild their
            # provider here so the task and its export stay credential-free.
            overrides = None
            if managed:
                overrides, credentials = guest_inference.native_settings()
                child_env = dict(os.environ, **credentials)
            argv = native_args(task['settings'], root if managed else None, overrides) + [
                'exec', *options, '-m', task['settings']['model'], '--skip-git-repo-check',
                '--json', '-C', str(work), '-o', str(root / 'final.txt'), prompt(task),
            ]
        with (root / 'events.jsonl').open('xb') as output, (root / 'stderr.txt').open('xb') as errors:
            process = spawner(argv, env=child_env, stdin=subprocess.DEVNULL, stdout=output, stderr=errors,
                              start_new_session=True, close_fds=True)
            deadline = clock() + task['timeout_seconds']
            while not child_exited(process):
                if (root.parent / 'cancel.json').exists():
                    raise TesterError('guest tester cancelled by its owning coordinator')
                if clock() >= deadline:
                    raise TesterError('guest tester exceeded its deadline')
                if sum((root / name).stat().st_size for name in ('events.jsonl', 'stderr.txt')) > MAX_LOG:
                    raise TesterError('guest tester output exceeded its bound')
                # Scheduling backoff follows an owned-child readiness check;
                # elapsed time never establishes product or GUI readiness.
                pause(min(0.5, max(0, deadline - clock())))
            stop_owned_group(process)
            cleanup_ok = True
        if process.returncode != 0:
            raise TesterError('guest tester process failed; inspect retained diagnostics')
        if sum((root / name).stat().st_size for name in ('events.jsonl', 'stderr.txt')) > MAX_LOG:
            raise TesterError('guest tester output exceeded its bound')
        result = work / 'result.json'
        if managed:
            final = root / 'final.txt'
            if not final.is_file() or final.stat().st_size > MAX_INPUT:
                raise TesterError('managed tester did not return a bounded final observation')
            reported = json.loads(final.read_text())
            try:
                observation = managed_result(task, root, reported)
            except TesterError as error:
                # A failed command must retain its receipt and any genuine UI
                # captures even when it was the first operation of the turn.
                # final.txt preserves the model's original claim separately.
                record = root / 'managed-operations.json'
                evidence = json.loads(record.read_text())['receipts'] if record.is_file() else []
                # Keep a product claim available for review and a permission
                # refusal available to stop the host scheduler, even if the
                # enclosing execution failed to import the observation.
                reported_status = reported.get('status') if isinstance(reported, dict) else None
                claimed_failure = reported_status in ('fail', 'permission-block')
                detail = (str(reported.get('detail', '')) + '\nUnverified because: ' + str(error)
                          if claimed_failure else str(error))
                observation = {'identity': {key: task[key] for key in ('attempt', 'run_id', 'pass_id', 'check_id')},
                               'status': reported_status if claimed_failure else 'automation-failure',
                               'detail': detail[:4000],
                               'evidence': evidence, 'continuity': None}
                result.write_text(json.dumps(observation, indent=2) + '\n')
                raise
            result.write_text(json.dumps(observation, indent=2) + '\n')
        if result.is_symlink() or not result.is_file() or result.stat().st_size > MAX_INPUT:
            raise TesterError('guest tester did not retain a bounded result')
        events = [json.loads(line) for line in (root / 'events.jsonl').read_text().splitlines() if line]
        raw = result.read_bytes()
        (root / 'model-result.json').write_bytes(raw)
        value = retain_native_captures(task, json.loads(raw), work, events)
        value = validate_observation(task, value, work)
        try:
            value = validate_result(task, value, work, events)
        finally:
            # Export the reconciled verdict on success. On validation
            # failure retain the safe but unverified claim for diagnostics.
            (root / 'result.json').write_text(json.dumps(value, indent=2) + '\n')
        if value['status'] == 'automation-failure':
            raise TesterError('tester reported automation failure: ' + value['detail'])
        summary = {'format': 1, 'status': value['status'], 'result': value,
                   'native_calls': len(execution_calls(task, events)), 'exit_code': process.returncode}
    except BaseException as error:
        cleanup_error = None
        if process is not None and process.returncode is None:
            try:
                stop_owned_group(process)
                cleanup_ok = True
            except BaseException as cleanup:
                cleanup_error = str(cleanup)
        if process is not None and not cleanup_ok and cleanup_error is None:
            cleanup_error = 'owned-group cleanup was not observed'
        summary = {'format': 1, 'status': 'automation-failure', 'error': str(error),
                   'cleanup_error': cleanup_error,
                   'exit_code': process.returncode if process is not None else None}
        result = work / 'result.json'
        try:
            operations = root / 'managed-operations.json'
            if managed and not result.exists():
                claim = managed_failure_claim(task, root / 'final.txt')
                if claim is not None:
                    # Preserve the refusal or failure even if receipt salvage also fails.
                    summary['unverified_result'] = claim
                if operations.is_file():
                    record = json.loads(operations.read_text())
                    if claim is None:
                        claim = {'identity': {key: task[key] for key in ('attempt', 'run_id', 'pass_id', 'check_id')},
                                 'status': 'automation-failure', 'detail': str(error)[:4000], 'continuity': None}
                    claim = dict(claim, evidence=record['receipts'])
                if claim is not None:
                    result.write_text(json.dumps(claim))
            accepted = root / 'result.json'
            if accepted.is_file():
                summary['unverified_result'] = validate_observation(task, json.loads(accepted.read_text()), work)
            elif not result.is_symlink() and result.is_file() and result.stat().st_size <= MAX_INPUT:
                raw = result.read_bytes()
                (root / 'model-result.json').write_bytes(raw)
                events_path = root / 'events.jsonl'
                size = sum((root / name).stat().st_size for name in ('events.jsonl', 'stderr.txt'))
                value = failure_observation(task, raw, work, events_path, size <= MAX_LOG)
                summary['unverified_result'] = value
                accepted.write_text(json.dumps(value, indent=2) + '\n')
        except (OSError, ValueError, RuntimeError):
            pass
        (root / 'execution.json').write_text(json.dumps(summary, indent=2) + '\n')
        export_attempt(root, summary)
        state.write_text(json.dumps({'attempt': task['attempt'],
                                    'phase': 'cleanup-failed' if cleanup_error else 'stopped'}))
        raise
    (root / 'execution.json').write_text(json.dumps(summary, indent=2) + '\n')
    export_attempt(root, summary)
    state.write_text(json.dumps({'attempt': task['attempt'], 'phase': 'stopped'}))
    return summary


def main():
    """Refuse accidental host execution before reading task input or starting any test child."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--task', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    virtual = subprocess.run(['/usr/sbin/sysctl', '-n', 'kern.hv_vmm_present'],
                             capture_output=True, check=True, timeout=5)
    if virtual.stdout.strip() != b'1':
        raise TesterError('executor requires a virtualized Mac guest')
    if args.task.is_symlink() or args.task.stat().st_size > MAX_INPUT:
        raise TesterError('task input is missing, redirected or too large')
    os.umask(0o077)
    def interrupted(signum, frame):
        """Route controller cancellation through the executor's owned-child cleanup."""
        raise TesterError('guest executor interrupted')
    signal.signal(signal.SIGTERM, interrupted)
    signal.signal(signal.SIGINT, interrupted)
    summary = run(json.loads(args.task.read_text()), args.output)
    print(json.dumps({'status': summary['status'], 'native_calls': summary['native_calls']}), flush=True)
    return 0 if summary['status'] == 'pass' else 1


if __name__ == '__main__':
    try:
        raise SystemExit(main())
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as error:
        print(f'guest tester failed: {error}', flush=True)
        raise SystemExit(1)
