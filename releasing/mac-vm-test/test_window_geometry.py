"""Validate window identity, native-image calibration and the complete gesture proof.

Fictional measurements isolate bad evidence from bad product behavior. The
separate guest Swift probe establishes that actual native measurements run.
"""

import base64
import copy
import unittest

from test_guest_tester import PNG
from window_geometry import (NoGestureEffect, calibrate, image_metadata, require_frame_changes, require_samples,
                             require_window_trace, select_frame, settle)


def observation():
    """Supply one owned window while leaving unrelated windows in the raw native inventory."""
    return {'format': 1, 'display_count': 1, 'display': {}, 'windows': [
        {'pid': 101, 'window_id': 7, 'layer': 0, 'bounds': {'X': 112, 'Y': 51, 'Width': 800, 'Height': 600}},
        {'pid': 202, 'window_id': 8, 'layer': 0, 'bounds': {'X': 0, 'Y': 0, 'Width': 1024, 'Height': 768}}]}


def trace(misses=()):
    """Skip the given numbered toggles (4–7) without correcting the later gestures or control frames."""
    ordinary, enlarged = (137, 76, 800, 600), (0, 24, 1024, 744)
    rectangles = [(112, 51, 800, 600), (187, 101, 800, 600), ordinary]
    current = ordinary
    for number in range(4, 11):
        if number <= 7 and number not in misses:
            current = enlarged if current == ordinary else ordinary
        rectangles.append(current)
    return [{'target': 'farhelm', 'observation': {
        'frame': dict(window_id=7, pid=101, **dict(zip(('x', 'y', 'width', 'height'), rectangle))),
        'image': {'sequence': number, 'sha256': 'fixture-image'}, 'image_scale': {'x': 2, 'y': 2}}}
        for number, rectangle in enumerate(rectangles, 1)]


class WindowGeometryTests(unittest.TestCase):
    """A plausible image or rectangle is insufficient without the whole same-window trace."""

    def test_animated_zoom(self):
        """Intermediate frames can repeat. Only the first three consecutive matches count."""
        widths = iter([800, 810, 810, 910, 1024, 1024, 1024])

        def query(request, deadline):
            """Repeat a mid-animation size twice before reaching the zoomed size."""
            value = observation()
            value['windows'][0]['bounds']['Width'] = next(widths)
            return dict(value, request=request)

        proof = {}
        proof['frame'] = settle(query, 'frame4', 101, None, proof, clock=lambda: 0, pause=lambda _: None)
        require_samples('frame4', proof, 101)
        self.assertEqual(proof['frame']['width'], 1024)
        self.assertEqual([row['request'] for row in proof['samples']], ['frame4-4', 'frame4-5', 'frame4-6'])
        # None of these corruptions changes the final, plausible rectangle.
        for change in (dict(request='frame3-5'), dict(request='frame4-4'), dict(frame=dict(proof['frame'], pid=99)),
                       dict(frame=dict(proof['frame'], height=float('nan')))):
            damaged = copy.deepcopy(proof)
            damaged['samples'][1].update(change)
            with self.subTest(change=change), self.assertRaises((ValueError, RuntimeError)):
                require_samples('frame4', damaged, 101)
        with self.assertRaises(ValueError):
            require_samples('frame4', proof, 202)
        with self.assertRaises(ValueError):
            require_samples('frame4', dict(proof, samples=proof['samples'][1:]), 101)

    def test_no_settled_sample(self):
        """Continuous motion must time out without accepting the last observed rectangle."""
        elapsed = [0]

        def query(request, deadline):
            """Every interval changes the position, even as the deadline approaches."""
            value = observation()
            value['windows'][0]['bounds']['X'] += sum(elapsed)
            return dict(value, request=request)

        proof = {}
        with self.assertRaisesRegex(RuntimeError, 'did not settle'):
            settle(query, 'frame5', 101, None, proof, clock=lambda: sum(elapsed), pause=elapsed.append)
        self.assertAlmostEqual(sum(elapsed), 2)
        self.assertEqual(len(proof['samples']), 3)
        self.assertNotIn('frame', proof)

    def test_lost_window_during_settling(self):
        """A second window cannot replace the first, even halfway through the initial marker."""
        initial, other = observation(), observation()
        other['windows'][0]['window_id'] += 1
        for value, reason in ((other, 'absent'), (dict(observation(), windows=[]), 'absent'),
                              (dict(observation(), request='frame1-0'), 'stale')):
            with self.subTest(value=value), self.assertRaisesRegex(RuntimeError, reason):
                replies = iter([dict(initial, request='frame1-0'), {'request': 'frame1-1', **value}])
                settle(lambda *_: next(replies), 'frame1', 101, None, {}, clock=lambda: 0, pause=lambda _: None)

    def test_native_image_dimensions_use_bytes_not_a_display_scale_guess(self):
        """The native provider's image can have a different scale from the virtual display's reported pixels."""
        metadata = image_metadata({'data': base64.b64encode(PNG).decode()}, 1)
        self.assertEqual((metadata['width'], metadata['height']), (1, 1))
        jpeg = bytes.fromhex('ffd8ffc0000b0804b0064001011100ffd9')
        metadata = image_metadata({'data': base64.b64encode(jpeg).decode()}, 2)
        self.assertEqual((metadata['width'], metadata['height']), (1600, 1200))
        frame = select_frame(observation(), {101})
        self.assertEqual(calibrate(frame, metadata), {'x': 2, 'y': 2})

    def test_corrupt_image_and_incompatible_crop_cannot_calibrate_motion(self):
        """Incomplete headers or a different-shaped crop cannot establish the coordinate mapping for a drag."""
        with self.assertRaisesRegex(RuntimeError, 'dimensions'):
            image_metadata({'data': base64.b64encode(b'not a native image').decode()}, 1)
        frame = select_frame(observation(), {101})
        with self.assertRaisesRegex(RuntimeError, 'aspect ratios'):
            calibrate(frame, {'width': 1600, 'height': 600, 'sequence': 1})
        self.assertIsNone(calibrate(frame, None))

    def test_window_is_pinned_to_both_process_and_window_id(self):
        """A replacement app window must not satisfy a later observation merely because its size matches."""
        value = observation()
        pinned = select_frame(value, {101})
        value['windows'][0]['window_id'] = 99
        with self.assertRaisesRegex(RuntimeError, 'absent or ambiguous'):
            select_frame(value, {101}, pinned)
        value = observation()
        with self.assertRaisesRegex(RuntimeError, 'ambiguous'):
            select_frame(value, {101, 202})
        value['windows'][0]['bounds']['Width'] = 0
        with self.assertRaisesRegex(RuntimeError, 'geometry'):
            select_frame(value, {101})

    def test_complete_trace_and_each_distinct_failure_boundary(self):
        """Moves, size preservation, both restores and stationary controls are independent acceptance obligations."""
        require_window_trace(trace())
        rows = trace()
        other = copy.deepcopy(rows[0])
        other['observation']['image'] = None
        other['observation']['frame']['pid'] += 1
        with self.assertRaisesRegex(RuntimeError, 'identity'):
            require_window_trace([other, *rows])
        failures = [('x', 1, 112), ('width', 2, 801), ('width', 3, 100),
                    ('x', 4, 150), ('height', 5, 100), ('y', 6, 80), ('x', 8, 140), ('pid', 9, 999)]
        for key, index, value in failures:
            with self.subTest(key=key, index=index):
                rows = trace()
                rows[index]['observation']['frame'][key] = value
                if index == 1 and key == 'x':
                    rows[index]['observation']['frame']['y'] = 51
                with self.assertRaises(RuntimeError):
                    require_window_trace(rows)
        with self.assertRaisesRegex(RuntimeError, 'ten native'):
            require_window_trace(trace()[:-1])

    def test_zoom_has_to_work_before_a_toggle_counts_as_missed(self):
        """One lost double-click is a delivery problem, but a window that can't zoom and return is a broken title bar.

        `NoGestureEffect` lets the operator's account downgrade the result, so it must not cover a window that never
        zooms, or one where only the sidebar's bar or only the main row still does.
        """
        frames = [row['observation']['frame'] for row in trace()]
        ordinary, enlarged = frames[2:4]
        shrunk = dict(ordinary, width=ordinary['width'] / 2)
        shifted = dict(ordinary, x=ordinary['x'] + 20)

        def check(*toggles):
            """Follow the drags with these four frames and stationary controls, and return the verdict's error."""
            with self.assertRaises(RuntimeError) as caught:
                require_frame_changes([*frames[:3], *toggles, toggles[-1]])
            return caught.exception

        for toggles in ((shrunk,) * 4, (shifted,) * 4, (ordinary,) * 4, (enlarged,) * 4,
                        (ordinary, enlarged, enlarged, enlarged), (enlarged, shrunk, enlarged, ordinary),
                        (enlarged, ordinary, ordinary, ordinary), (ordinary, ordinary, enlarged, ordinary),
                        (enlarged, ordinary, dict(enlarged, width=enlarged['width'] + 9), ordinary)):
            with self.subTest(toggles=toggles):
                error = check(*toggles)
                self.assertNotIsInstance(error, NoGestureEffect)
                self.assertIn('did not enlarge and restore', str(error))
        for missed in ((ordinary, enlarged, ordinary, enlarged), (enlarged, enlarged, ordinary, enlarged),
                       (enlarged, ordinary, ordinary, enlarged), (enlarged, ordinary, enlarged, enlarged)):
            with self.subTest(missed=missed):
                self.assertIsInstance(check(*missed), NoGestureEffect)

    def test_control_motion_cannot_be_hidden_by_a_later_restoration(self):
        """Every frame-only control observation matters, even when the next screenshot shows the prior frame again."""
        rows = trace()
        moved = copy.deepcopy(rows[6])
        moved['observation']['frame']['x'] += 10
        rows.insert(7, moved)
        with self.assertRaisesRegex(RuntimeError, 'control interaction'):
            require_window_trace(rows)
        moved['observation']['image'] = None
        with self.assertRaisesRegex(RuntimeError, 'control interaction'):
            require_window_trace(rows)

if __name__ == '__main__':
    unittest.main()
