"""Prepare public Skydive inputs without a VM or an assignment.

Only immutable, versioned inputs go here. Each guest still checks the public
tag, downloads all three inputs, verifies signatures and downloads the actual
payloads. The update branch still depends on /latest at the time of upgrade.
"""

import base64
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import zlib

from control import atomic_json
from trial_guest import FORMAL_FILES, FRESH_PAIRS
from update_path import version

PREFETCH = ('install.sh', 'SHA256SUMS.minisig', 'SHA256SUMS')


def helpers():
    """Bundle only the same allowlist the operator would get on a cold start."""
    return {name: Path(__file__).with_name(name).read_text() for name in FORMAL_FILES}


def prepare_inputs(run, pairs):
    """Prepare one bundle per run and one installer per distinct old release.

    Publish each cache entry atomically. An ask racing the worker takes the
    ordinary path for missing entries. No workflow lock, guest state, credentials
    or acceptance receipts are involved. A missing old release only matters
    when an assignment actually needs it.
    """
    from brick_test import metadata

    bundle = json.dumps(helpers()).encode()
    packed = base64.b64encode(zlib.compress(bundle)).decode()
    atomic_json(run.directory / 'helpers.json', dict(packed=packed))
    tags = dict.fromkeys(run.selected(pair)['previous'] for pair in pairs if pair not in FRESH_PAIRS)

    def prepare_previous(tag):
        """Give each guest a reference copy for detecting changes to the public files."""
        try:
            inputs, _ = metadata(tag)
            atomic_json(run.directory / f'inputs-{tag}.json',
                        {name: base64.b64encode(inputs[name]).decode() for name in PREFETCH})
        except Exception as error:
            # Never persist the response or an arbitrary exception message.
            return type(error).__name__
        return 'prepared'

    with ThreadPoolExecutor(max_workers=3) as pool:
        return dict(zip(tags, pool.map(prepare_previous, tags)))


def staged_files(run, pair, checks):
    """Fall back to the checkout after a coordinator repair or incomplete prefetch.

    Compare the actual bundle against current source before sending code
    into a credentialed guest. The guest gets only the files for this pair.
    """
    files = helpers()
    payload = dict(files=files)
    try:
        packed = json.loads((run.directory / 'helpers.json').read_text())['packed']
        if json.loads(zlib.decompress(base64.b64decode(packed))) == files:
            payload = dict(packed=packed)
    except (OSError, ValueError, TypeError, KeyError, zlib.error):
        pass
    if 'p2-feedback-send' in checks:
        return payload

    inputs = {}
    for key in ('candidate', 'previous'):
        if key == 'previous' and pair in FRESH_PAIRS:
            continue
        tag = run.data['plan']['candidate'] if key == 'candidate' else run.selected(pair)['previous']
        version(tag)
        try:
            if key == 'candidate':
                directory = run.directory / 'candidate-inputs'
                values = {name: base64.b64encode((directory / name).read_bytes()).decode() for name in PREFETCH}
            else:
                values = json.loads((run.directory / f'inputs-{tag}.json').read_text())
            for name in PREFETCH:
                value = values[name]
                if isinstance(value, str) and len(base64.b64decode(value, validate=True)) <= 1024 * 1024:
                    inputs[f'{tag}-{name}'] = value
        except (OSError, ValueError, TypeError, KeyError):
            continue
    payload['inputs'] = inputs
    return payload
