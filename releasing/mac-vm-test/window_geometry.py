"""Verify window movement independently of the runner's visual observations.

The provider crops images to the app and may use a different pixel scale from
the window server. Frame identity and image calibration therefore accompany
each native observation. Skydive uses the same frame checks without images.
"""

import base64
import hashlib
import math
import struct
import time


def image_metadata(value, sequence):
    """Read dimensions from genuine native PNG/JPEG bytes without rendering or editing them."""
    if not isinstance(value.get('data'), str) or len(value['data']) > 24 * 1024 * 1024:
        raise RuntimeError('native image exceeds the evidence bound')
    data = base64.b64decode(value['data'], validate=True)
    width = height = None
    if data.startswith(b'\x89PNG\r\n\x1a\n') and len(data) >= 24 and data[12:16] == b'IHDR':
        width, height = struct.unpack('>II', data[16:24])
    elif data.startswith(b'\xff\xd8'):
        offset = 2
        while offset + 3 < len(data):
            if data[offset] != 0xff:
                break
            while offset < len(data) and data[offset] == 0xff:
                offset += 1
            if offset >= len(data):
                break
            marker = data[offset]
            offset += 1
            if marker in (0xd9, 0xda):
                break
            if marker == 0x01 or 0xd0 <= marker <= 0xd7:
                continue
            length = int.from_bytes(data[offset:offset + 2], 'big')
            if length < 2 or offset + length > len(data):
                break
            if marker in (0xc0, 0xc1, 0xc2, 0xc3, 0xc5, 0xc6, 0xc7, 0xc9, 0xca, 0xcb, 0xcd, 0xce, 0xcf) and length >= 7:
                height, width = struct.unpack('>HH', data[offset + 3:offset + 7])
                break
            offset += length
    if width is None or not 0 < width <= 20000 or not 0 < height <= 20000:
        raise RuntimeError('native image has no supported bounded PNG/JPEG dimensions')
    return {'width': width, 'height': height, 'sha256': hashlib.sha256(data).hexdigest(), 'sequence': sequence}


def select_frame(value, process_ids, pinned=None):
    """Refuse ambiguous or replaced windows instead of measuring whichever one happens to appear first."""
    if value.get('format') != 1 or value.get('display_count') != 1:
        raise RuntimeError('window measurements require the single-display guest fixture')
    windows = [row for row in value['windows'] if row['pid'] in process_ids and row['layer'] == 0]
    if pinned is not None:
        windows = [row for row in windows if (row['window_id'], row['pid']) == (pinned['window_id'], pinned['pid'])]
    if len(windows) != 1:
        raise RuntimeError('the original owned native window is absent or ambiguous')
    window = windows[0]
    bounds = window['bounds']
    coordinates = [bounds[key] for key in ('X', 'Y', 'Width', 'Height')]
    frame = {'window_id': window['window_id'], 'pid': window['pid'],
             **dict(zip(('x', 'y', 'width', 'height'), coordinates))}
    require_frame(frame)
    return frame


def require_frame(frame):
    """Apply the same geometry checks to a native selection and a retained Skydive sample."""
    if (not isinstance(frame, dict)
            or any(type(frame[key]) is not int or frame[key] <= 0 for key in ('window_id', 'pid'))):
        raise RuntimeError('native window identity is invalid')
    coordinates = [frame[key] for key in ('x', 'y', 'width', 'height')]
    if (any(type(number) not in (int, float) or not math.isfinite(number) for number in coordinates)
            or coordinates[2] <= 0 or coordinates[3] <= 0):
        raise RuntimeError('native window bounds are not finite positive geometry')


# Skydive's button tells us which gesture to measure. The guest asks
# for fresh geometry only during this bounded interval after the click.
MATCHES = 3
SAMPLE_INTERVAL = 0.06
SETTLE_SECONDS = 2
MAX_SAMPLES = math.ceil(SETTLE_SECONDS / SAMPLE_INTERVAL)


def settle(query, action, pid, pinned, proof, *, clock=time.monotonic, pause=time.sleep):
    """Give zoom and restore time to finish. Never wait for a *particular* result.

    Sample only after an explicit marker. Keep the three most recent
    observations even on failure. Once the window holds still for two
    60 ms intervals, the gesture oracle must judge those bounds.
    """
    samples = proof['samples'] = []
    deadline = clock() + SETTLE_SECONDS
    for index in range(MAX_SAMPLES):
        if clock() >= deadline:
            break
        request = f'{action}-{index}'
        value = query(request, deadline)
        if value.get('request') != request or clock() >= deadline:
            raise RuntimeError('missing or stale window measurement')
        frame = select_frame(value, {pid}, pinned)
        pinned = frame
        samples.append(dict(request=request, frame=frame))
        del samples[:-MATCHES]
        if len(samples) == MATCHES and all(row['frame'] == frame for row in samples):
            return frame
        pause(min(SAMPLE_INTERVAL, max(0, deadline - clock())))
    raise RuntimeError('window did not settle')


def require_samples(action, facts, pid):
    """A final rectangle alone cannot establish that this marker had settled."""
    frame, samples = facts['frame'], facts['samples']
    require_frame(frame)
    if frame['pid'] != pid or not isinstance(samples, list) or len(samples) != MATCHES:
        raise ValueError('missing owned window measurements')
    first = samples[0]['request']
    if not isinstance(first, str) or not first.startswith(action + '-'):
        raise ValueError('wrong window marker')
    start = int(first.removeprefix(action + '-'))
    if not 0 <= start <= MAX_SAMPLES - MATCHES:
        raise ValueError('unexpected window sample number')
    for index, row in enumerate(samples, start):
        require_frame(row['frame'])
        if row['request'] != f'{action}-{index}' or row['frame'] != frame:
            raise ValueError('missing or unsettled window measurement')


def calibrate(frame, image, previous=None):
    """Use the actual app image scale; a virtual display's reported pixels can describe a different scale.

A new image is paired with the current measured frame. Before the first image,
uncalibrated bounds still establish room to move without taking an extra image.
Between images, retain
that mapping: a frame query after a gesture is still useful before the next
screenshot. Neither a resize nor a drag is inferred from image dimensions.
"""
    if image is None:
        return None
    if previous is not None and previous['image'] is not None and previous['image']['sequence'] == image['sequence']:
        return previous['image_scale']
    scale = {'x': image['width'] / frame['width'], 'y': image['height'] / frame['height']}
    if not math.isclose(scale['x'], scale['y'], rel_tol=0.01):
        raise RuntimeError('native image and measured window have inconsistent aspect ratios')
    return scale


def require_window_trace(history):
    """A passing title-bar test needs measured moves, zoom/restores and stationary controls.

Ten actual image observations define the recipe's S1..S10 states. Additional
frame-only observations after control gestures must also remain stationary.
The native event stream separately proves the gestures and image provenance.
"""
    owned = [row['observation'] for row in history if row['target'] == 'farhelm']
    for row in owned:
        require_frame(row['frame'])
    # Even an intermediate sample without an image must refer to the
    # pinned window. Selecting just gesture endpoints loses that evidence.
    if len({(row['frame']['window_id'], row['frame']['pid']) for row in owned}) > 1:
        raise RuntimeError('window trace changed its owned process/window identity')
    rows = [row for row in owned if row['image'] is not None]
    images = {}
    for row in rows:
        images.setdefault(row['image']['sequence'], row)
    if len(images) != 10:
        raise RuntimeError('window trace needs all ten native acceptance image states')
    states = [row['frame'] for row in images.values()]
    control_sequence = list(images)[6]
    control_start = next(index for index, row in enumerate(owned)
                         if row['image'] is not None and row['image']['sequence'] == control_sequence)
    require_frame_changes(states[:6] + [row['frame'] for row in owned[control_start:]])


class NoGestureEffect(RuntimeError):
    """Unchanged bounds alone can't distinguish a lost gesture from an app bug."""


class MissedToggle(NoGestureEffect):
    """Only an isolated missed double-click warrants the panel's Finder folder check."""


class FrameViolation(RuntimeError):
    """The measured behavior fails the check even if Finder also missed input."""


def require_frame_changes(states):
    """Check window-server facts common to operator and native evidence.

    Callers establish their own provenance and ordering. The first seven
    frames span two drags and two zoom cycles. Every subsequent sample
    must retain the seventh frame, even if a missed toggle left it enlarged.

    One double-click that changed nothing counts as a missed gesture,
    because the other three then show the window enlarging and coming back.
    With two or more, one of the title bar's two areas may not zoom at all.
    That is a failure, whatever the operator says about delivery.
    """
    identity = {(row['window_id'], row['pid']) for row in states}
    if len(identity) != 1:
        raise RuntimeError('window trace changed its owned process/window identity')
    def same(left, right, keys):
        """Compare window-server coordinates with only floating-point representation tolerance."""
        return all(math.isclose(left[key], right[key], abs_tol=0.000001, rel_tol=0) for key in keys)
    rectangle = ('x', 'y', 'width', 'height')
    # Defer unchanged gestures until we've ruled out independent evidence
    # of a regression (e.g. a control interaction moving the window).
    unchanged = False
    for before, after in ((states[0], states[1]), (states[1], states[2])):
        unchanged |= same(before, after, rectangle)
        if not same(before, after, ('width', 'height')):
            raise FrameViolation('title-bar drag did not move the same-sized window')
    # Losing just one toggle reverses the meaning of every later
    # double-click, so don't expect a particular frame at each step. The
    # window may only ever be in its ordinary frame or one larger one.
    ordinary = states[2]
    enlarged = next((row for row in states[3:7] if not same(row, ordinary, rectangle)), ordinary)
    missed = sum(same(before, after, rectangle) for before, after in zip(states[2:6], states[3:7]))
    if (enlarged['width'] * enlarged['height'] <= ordinary['width'] * ordinary['height'] or missed > 1
            or any(not same(row, ordinary, rectangle) and not same(row, enlarged, rectangle) for row in states[3:7])):
        raise FrameViolation('title-bar zoom did not enlarge and restore the prior frame')
    baseline = states[6]
    if any(not same(row, baseline, rectangle) for row in states[6:]):
        raise FrameViolation('a control interaction moved or resized the window')
    if unchanged:
        raise NoGestureEffect('title-bar gesture had no effect')
    if missed == 1:
        raise MissedToggle('one title-bar double-click had no effect')
