"""Drive one supervised assignment from the first guest Terminal helper.

The panel can echo one offer or give up control. It has no access to the
sequence and can't supply a command. The first helper itself is the explicit
install (or P2 feed) request. Subsequent operations need individual clicks.
"""

import json
from contextlib import suppress
import os
from pathlib import Path
import select
import subprocess
import sys
import time

import skydive_commands
import trial_commands as gate


# These describe what the operator just did. Equal bounds tell us nothing
# about which stationary control was exercised.
FRAME_LABELS = dict(zip(skydive_commands.FRAMES, (
    'Initial window', 'Sidebar dragged', 'Main dragged', 'Sidebar double-click 1', 'Sidebar double-click 2',
    'Main double-click 1', 'Main double-click 2', 'Agent dragged', 'Delete dragged', 'Shell opened',
    'Agent selected', 'Shell selected', 'Agent reselected', 'Delete confirmation', 'Delete cancelled',
    'Shell closed', 'Gear dragged', 'Settings open', 'Settings closed',
), strict=True))


def label(command):
    """Keep the same name in the assignment, on screen and in the evidence."""
    if command in FRAME_LABELS:
        return f'F{command[5:]} {FRAME_LABELS[command]}'
    return command


def drive(root, identity, first, exchange):
    """Consume a single, assignment-bound offer at each saved sequence position.

    Recheck under the export lock after every wait. A dead panel leaves
    ownership set, even if it died before showing the last result. No
    subsequent Terminal invocation may infer that a handover was safe.
    """
    with gate.sequence(root, identity) as state:
        if ('skydive' not in state['task']['context'] or len(state['steps']) != 1 or 'control' in state
                or gate.next_command(root, state) != first):
            raise RuntimeError('control already started or wrong initial helper')
        state['control'] = 'panel'
        gate.write_json(root / 'sequence.json', state, replace=True)
    command = first
    status = ''
    started = time.monotonic()
    while True:
        position = len(state['steps'])
        token = f'{identity}:{position}:{command}' if command else ''
        try:
            caption = label(command) if command else ''
            if status == gate.CHECK_FINDER:
                caption = gate.FINDER_ACTION
            response = exchange(dict(task=identity, status=status, label=caption,
                                     token=token, starting=not status))
            if response is not None and (not token or response not in (token, 'terminal:' + token)):
                raise RuntimeError('unexpected control input')
        except Exception as error:
            # Preserve only fixed names. Neither a broken pipe nor a
            # diagnostic write may grant a retry or change a frozen export.
            with suppress(OSError, RuntimeError, ValueError), gate.sequence(root, identity) as saved:
                if not (root / 'closed').exists():
                    saved['panel_error'] = dict(command=command, error=type(error).__name__)
                    gate.write_json(root / 'sequence.json', saved, replace=True)
            raise
        if response is None:  # Export closed the gate, including after an early operator stop.
            return
        with gate.sequence(root, identity) as state:
            if (state.get('control') != 'panel' or position != len(state['steps'])
                    or gate.next_command(root, state) != command):
                raise RuntimeError('obsolete control input')
            if response != token:
                if not status:
                    raise RuntimeError('handover before first receipt')
                state['control'] = 'terminal'
                gate.write_json(root / 'sequence.json', state, replace=True)
                print('TERMINAL READY - next', command)
                return
            if not status:
                state['panel_startup_seconds'] = time.monotonic() - started
            gate.advance(root, state, command, source='control' if status else 'terminal')
            status = gate.result(command, state)
            if status.startswith('STOP'):
                print(status, flush=True)
            if status.startswith('STOP') or status == gate.CHECK_FINDER:
                command = None
                continue
            command = gate.next_command(root, state)
            if not command:
                status = 'Complete · ' + status


def panel_exchange(root, panel, offer, *, clock=time.monotonic):
    """One short atomic pipe write per click. Reject partial, queued or lost replies.

    An idle panel holds no lock, so collection can close it without asking
    the operator for another click. The timeout only stops the helper.
    """
    panel.stdin.write(json.dumps(offer).encode() + b'\n')
    deadline = clock() + (180 if offer['starting'] else 4 * 3600)
    while not (root / 'closed').exists():
        if clock() >= deadline:
            if not offer['token']:
                return None
            raise TimeoutError('control idle')
        if select.select([panel.stdout], [], [], 0.5)[0]:
            reply = os.read(panel.stdout.fileno(), 512)
            if not reply.endswith(b'\n') or reply.count(b'\n') != 1 or panel.poll() is not None:
                raise RuntimeError('control stopped or ambiguous click')
            return reply[:-1].decode()
    return None


def main():
    """Close both helpers even on failed delivery. Neither survives its input pipe."""
    os.umask(0o077)
    root = Path(__file__).resolve().parent
    _, identity, first = sys.argv
    with subprocess.Popen(['/usr/bin/swift', str(root / 'skydive_control.swift')],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, bufsize=0) as panel:
        try:
            with skydive_commands.frame_sampler():
                drive(root, identity, first, lambda offer: panel_exchange(root, panel, offer))
        finally:
            panel.stdin.close()
            try:
                panel.wait(timeout=2)
            except subprocess.TimeoutExpired:
                panel.kill()


if __name__ == '__main__':
    try:
        main()
    except Exception:
        sys.exit('STOP - panel or sequence unavailable. Do not retry.')
