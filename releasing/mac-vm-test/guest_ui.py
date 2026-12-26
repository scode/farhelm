"""Translate single UI actions to the official native provider, with owned restarts.

The model still chooses controls from fresh native state. It cannot batch a
restart with a read of the disappearing process, write JavaScript, or launch an
app to hide a failed restart. All returned state/images remain provider output.
"""

import json
import math
import time

from checkpoint_contract import relaunch_checks_app_only, required_operations
from window_geometry import image_metadata


METHODS = {'getAXState': (0, 1), 'getScreenshot': (0, 1), 'getAXStateAndScreenshot': (0, 1),
           'click': (1, 2), 'drag': (2, 2), 'scroll': (2, 3),
           'setValue': (2, 2), 'performSecondaryAction': (2, 2), 'paste': (1, 2),
           'pressKey': (1, 2)}


class RunningTimeout(RuntimeError):
    """Carry the final sample to the caller even when the guest receipt won't leave the VM."""

    def __init__(self, observed):
        super().__init__('app did not return a running expected version before native binding')
        self.observed = observed


def wait_running(operations, expected, *, label, previous_pids=None, clock=time.monotonic, pause=time.sleep,
                 supervisor=True):
    """Establish process readiness after an owned launch or restart without another UI action.

By default the app's local supervisor must run the expected version too. With
`supervisor=False` a new app process with the expected installed bundle is
enough: a pass that checks the supervisor's upgrade in a checkpoint of its own
must be able to reach it, Update action included, when the relaunched app came
back with its supervisor still on the old version.
"""
    deadline = clock() + 60
    while True:
        observed = operations.version()
        changed = previous_pids is None or (observed.get('desktop_pids')
                    and set(observed['desktop_pids']).isdisjoint(previous_pids))
        ready = (observed['running_versions'] == [expected] if supervisor
                 else observed['installed'] == expected and observed['bundle'] == expected)
        if observed['desktop_running'] and ready and changed:
            return observed
        if clock() >= deadline:
            operations.receipt(label + '-timeout', observed)
            raise RunningTimeout(observed)
        pause(0.25)


def tool_definition():
    """Expose documented native methods as data, never model-authored executable code."""
    return {'name': 'brick_ui', 'description': '''Perform ONE genuine guest-native UI operation.
Use target desktop/method getState/args [] for inventory and first-use native docs.
Use target finder or farhelm/method bind/args [] to bind that existing guest app.
Then use the documented app method name and a positional args array, e.g.
{"target":"farhelm","method":"click","args":[8]} or getAXState with
[{"disableDiffing":true}]. Each request performs one call; read fresh state after
input. No JavaScript or arbitrary app names. Use paste for exact text entry.
Farhelm fields can expose a writable value without a writable selection.
Leave correct defaults alone. To replace a single line, triple-click it.
Check a fresh screenshot for the full selection before pasting, then verify
the resulting value. The native selectText method is available only as finderSelectText
on target finder, with the same arguments.
AX can list controls outside a scrollable dialog's viewport. Before clicking
an element, inspect a fresh native screenshot and scroll it visibly into view;
an AX index alone does not establish that a control is onscreen.
typeText is not exposed because partial text delivery was observed. Verify the
reactive field value before submitting. For the actual Restart to update
button first capture its visible menu, then use method restart with its center
coordinates as args [[x,y]], never ordinary click or an accessibility index.
That action clicks once, waits for the candidate process, and rebinds only after
observing it running. It never launches an absent Farhelm. Use method quit with
args [] to send Command-Q to bound Farhelm. For reopen, take the before sample
first. For a staged updater override, quit the running previous release once
before launch_override. For signed announcements, verify publication first and
bind again after the staged launch before the second Quit. Native images are
returned unchanged. An AX-plus-screenshot request can return only menu AX text:
that is no captured image. Dismiss the menu normally and request the actual
acceptance screenshot. Tool/permission failures stop the attempt.''',
        'inputSchema': {'type': 'object', 'properties': {
            'target': {'type': 'string', 'enum': ['desktop', 'finder', 'farhelm']},
            'method': {'type': 'string', 'enum': sorted(set(METHODS) | {
                'getState', 'bind', 'restart', 'quit', 'finderSelectText'})},
            'args': {'type': 'array', 'items': {}}},
            'required': ['target', 'method', 'args'], 'additionalProperties': False}}


def native_request(message, code, title):
    """Keep the MCP client's request metadata on each call to the native provider.

    The provider can require the protocol version and client capabilities
    in params._meta even on the second call for a Restart. The bridge owns
    the tool name and arguments on both calls.
    """
    params = {'name': 'js', 'arguments': {'code': code, 'title': title}}
    if '_meta' in message['params']:
        params['_meta'] = message['params']['_meta']
    return dict(message, params=params)


class NativeUI:
    """Own binding and the process handoff while leaving visual judgment to the tester."""

    def __init__(self, operations, clock=time.monotonic, pause=time.sleep):
        self.operations = operations
        self.bound = set()
        self.restarted = False
        self.clock = clock
        self.pause = pause
        self.before_restart = None
        self.announcement_quits = set()
        self.image_sequence = 0

    def prepare(self, message):
        """Compile one validated native call; JSON arguments cannot add executable statements."""
        parameters = message['params']['arguments']
        if set(parameters) != {'target', 'method', 'args'}:
            raise RuntimeError('brick_ui accepts only target, method and positional args')
        target, method, args = (parameters[key] for key in ('target', 'method', 'args'))
        if target not in ('desktop', 'finder', 'farhelm') or not isinstance(args, list):
            raise RuntimeError('unsupported native target or arguments')
        if len(json.dumps(args)) > 32768:
            raise RuntimeError('native arguments exceed their bound')
        variable = 'brickFinder' if target == 'finder' else 'brickFarhelm'
        if method == 'getState' and target == 'desktop' and not args:
            code = 'await cua.getState();'
        elif method == 'bind' and target != 'desktop' and not args:
            code = self.bind_code(target)
        elif method == 'quit' and target == 'farhelm' and not args:
            self.require_quit_ready()
            code = f'await {variable}.pressKey("super+q");'
        elif method == 'restart' and target == 'farhelm' and len(args) == 1:
            point = args[0]
            if (not isinstance(point, list) or len(point) != 2 or any(
                    type(value) not in (int, float) or not math.isfinite(value) or value < 0 for value in point)):
                raise RuntimeError('restart requires coordinates from the visible native menu image')
            if self.operations.task['check_id'] != 'update-relaunch' or self.restarted:
                raise RuntimeError('native restart is not applicable or was already attempted')
            if target not in self.bound:
                raise RuntimeError('bind the running old app before selecting Restart')
            self.before_restart = self.operations.version()
            previous = self.operations.context['previous'].removeprefix('v')
            if (self.before_restart['running_versions'] != [previous]
                    or not self.before_restart.get('desktop_pids')):
                raise RuntimeError('the old process is absent before the updater restart')
            self.operations.receipt('restart-before', self.before_restart)
            self.restarted = True
            # The window disappears during this action. Use a point from its
            # native image, avoiding another AX element lookup at teardown.
            code = f'await {variable}.click({json.dumps(point)});'
        else:
            # The schema has one method list for both apps. Keep the Finder
            # alias out of METHODS so neither spelling can reach Farhelm.
            if target == 'finder' and method == 'finderSelectText':
                method = 'selectText'
                bounds = (2, 3)
            else:
                bounds = METHODS.get(method)
            if target == 'desktop' or target not in self.bound or bounds is None or not bounds[0] <= len(args) <= bounds[1]:
                raise RuntimeError('native method needs a bound app and its documented arguments')
            code = f'await {variable}.{method}({", ".join(json.dumps(value) for value in args)});'
        return native_request(message, code, f'{target}: {method}')

    def require_quit_ready(self):
        """Authorize Quit at the process boundary owned by the current checkpoint.

The provider acknowledges input. The managed launch separately checks for the
process to exit before opening the next app.
"""
        check = self.operations.task['check_id']
        completed = self.operations.completed
        if self.quits_for_update_override():
            if 'override_quit' in completed or 'launch_override' in completed:
                raise RuntimeError('native Quit was already attempted for this update override')
            observed = self.operations.version()
            previous = self.operations.context['previous'].removeprefix('v')
            if ('farhelm' not in self.bound
                    or not observed['desktop_running']
                    or observed['running_versions'] != [previous]):
                raise RuntimeError('bind the running previous release before native Quit')
            return
        if check == 'p2-announcements':
            if not self.operations.observations.get('announcements_feed', {}).get('available'):
                raise RuntimeError('verify publication before native Quit')
            staged = 'launch_announcements' in completed
            if staged in self.announcement_quits or 'relaunch_announcements' in completed:
                raise RuntimeError('native Quit was already attempted for this announcement launch')
            if 'farhelm' not in self.bound or not self.operations.version()['desktop_running']:
                raise RuntimeError('bind the running candidate before native Quit')
            return
        if check != 'reopen' or 'reopen_quit' in completed:
            raise RuntimeError('native Quit requires an update override, reopen or signed announcements attempt')
        before = self.operations.observations.get('continuity_reopen_before')
        if 'farhelm' not in self.bound or before is None:
            raise RuntimeError('bind the candidate and take the before sample before native Quit')
        if self.operations.version()['desktop_pids'] != before['desktop_pids']:
            raise RuntimeError('the before-sample app is absent or changed before native Quit')

    def quits_for_update_override(self):
        """The split P0 relaunch must use the updater left running by discovery.

Bonus pairs combine discovery and Restart to update in the relaunch checkpoint.
"""
        task = self.operations.task
        return 'launch_override' in required_operations(
            task['check_id'], task['pass_id'], self.operations.context.get('update_path'))

    def bind_code(self, target):
        """Refuse to use getApp as a launch fallback after a missing product restart."""
        if target == 'farhelm':
            if not self.operations.version()['desktop_running']:
                raise RuntimeError('Farhelm is absent; native binding cannot launch it')
            selector = str(self.operations.home / 'Applications/Farhelm.app')
            variable = 'brickFarhelm'
        else:
            selector, variable = 'com.apple.finder', 'brickFinder'
        return f'var {variable} = await cua.getApp({json.dumps(selector)});'

    def complete(self, parameters, response):
        """Bind window-check geometry to actual image bytes from either app.

The provider response stays unchanged. Some menu states return AX without an
image; that is an observation, not a failed tool. Clear the image association
so frame evidence cannot silently borrow a previous screenshot's calibration.
"""
        if parameters['method'] == 'bind':
            self.bound.add(parameters['target'])
        if parameters['method'] == 'quit':
            if self.operations.task['check_id'] == 'p2-announcements':
                self.announcement_quits.add('launch_announcements' in self.operations.completed)
            elif self.quits_for_update_override():
                self.operations.completed.add('override_quit')
            else:
                self.operations.completed.add('reopen_quit')
            self.bound.discard(parameters['target'])
        task = self.operations.task
        needs_geometry = task['check_id'] == 'window-drag'
        if (needs_geometry and parameters['target'] != 'desktop'
                and parameters['method'] in ('getScreenshot', 'getAXStateAndScreenshot')):
            images = [block for block in response.get('result', {}).get('content', []) if block.get('type') == 'image']
            if not images:
                self.operations.latest_images[parameters['target']] = None
                return
            if len(images) != 1:
                raise RuntimeError('native app capture returned ambiguous images')
            self.image_sequence += 1
            self.operations.latest_images[parameters['target']] = image_metadata(images[0], self.image_sequence)

    def settle_restart(self, message):
        """Wait on the actual candidate process before asking the native provider for its UI.

The click is never retried. Reading AX state while the old process disappears
can time out inside the provider, so readiness is a command-side process oracle.
Rebinding happens only after observing an already-running candidate, preserving
the acceptance requirement that the updater itself brought the app back.
"""
        candidate = self.operations.context['candidate'].removeprefix('v')
        after = wait_running(self.operations, candidate, label='restart',
                             previous_pids=self.before_restart['desktop_pids'], clock=self.clock, pause=self.pause,
                             supervisor=not relaunch_checks_app_only(self.operations.task))
        self.operations.receipt('restart-transition', {'before': self.before_restart, 'after': after})
        return native_request(message, self.bind_code('farhelm'), 'Bind the observed running candidate after Restart')
