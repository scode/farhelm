"""Verify window movement independently of the runner's visual observations.

The provider crops images to the app and may use a different pixel scale from
the window server. Frame identity and image calibration therefore accompany
each native observation. Skydive uses the same frame checks without images.
"""

import base64
import hashlib
import math
import struct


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
    if type(window['window_id']) is not int or window['window_id'] <= 0:
        raise RuntimeError('native window identity is invalid')
    bounds = window['bounds']
    coordinates = [bounds[key] for key in ('X', 'Y', 'Width', 'Height')]
    if (any(type(number) not in (int, float) or not math.isfinite(number) for number in coordinates)
            or coordinates[2] <= 0 or coordinates[3] <= 0):
        raise RuntimeError('native window bounds are not finite positive geometry')
    return {'window_id': window['window_id'], 'pid': window['pid'],
            **dict(zip(('x', 'y', 'width', 'height'), coordinates))}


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


def require_frame_changes(states):
    """Check window-server facts common to operator and native evidence.

    Callers establish their own provenance and ordering. The first seven
    frames span two drags and two zoom cycles. Every subsequent sample
    must retain the restored frame, even during a control interaction.
    """
    identity = {(row['window_id'], row['pid']) for row in states}
    if len(identity) != 1:
        raise RuntimeError('window trace changed its owned process/window identity')
    def same(left, right, keys):
        """Compare window-server coordinates with only floating-point representation tolerance."""
        return all(math.isclose(left[key], right[key], abs_tol=0.000001, rel_tol=0) for key in keys)
    rectangle = ('x', 'y', 'width', 'height')
    for before, after in ((states[0], states[1]), (states[1], states[2])):
        if same(before, after, ('x', 'y')) or not same(before, after, ('width', 'height')):
            raise RuntimeError('title-bar drag did not move the same-sized window')
    for before, zoomed, restored in ((states[2], states[3], states[4]), (states[4], states[5], states[6])):
        if zoomed['width'] * zoomed['height'] <= before['width'] * before['height'] or not same(before, restored, rectangle):
            raise RuntimeError('title-bar zoom did not enlarge and restore the prior frame')
    baseline = states[6]
    if any(not same(row, baseline, rectangle) for row in states[6:]):
        raise RuntimeError('a control interaction moved or resized the window')
