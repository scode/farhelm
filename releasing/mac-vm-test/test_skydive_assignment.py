"""Inspect what the supervised operator receives, independently of guest execution."""

import re
from types import SimpleNamespace
import unittest

from brick_test import checks
from checkpoint_contract import REMOTE_MAC_PASS
from control import Refused
from skydive_assignment import assignment, states
from trial_guest import FRESH, INSTALLER, UPDATER


class Assignment(unittest.TestCase):
    """A valid command elsewhere on the same pair can be unsafe in this exchange."""

    def setUp(self):
        """Use distinct host bindings and a private addendum to catch swapped or leaked instructions."""
        self.entry = dict(previous='v1.2.2', guests={'mac': {'name': 'test-window'}},
                          pending_task={'addendum': 'Inspect the launch menu.'},
                          ssh={'alias': 'test-peer'}, homes={'local': '/Users/first', 'remote': '/home/second'})
        profile = SimpleNamespace(values={'guest_tester': {'settings': {'model': 'chosen-model'}}})
        self.run = SimpleNamespace(selected=lambda pair: self.entry, profile=profile,
                                   data={'plan': {'candidate': 'v1.2.3'}, 'run_id': 'test-run'})

    def render(self, pair, keys):
        """Every handoff has to identify the exact guest and define a stopping point."""
        text = assignment(self.run, pair, 'current-id', keys)
        self.assertNotIn('~/', text)
        routine = text.split('Fallback only')[0]
        self.assertEqual(re.findall(r'/Users/first/(?:trial|p2)/(\w+)', routine),
                         ['feed' if 'p2-feedback-send' in keys else 'install'])
        self.assertIn('click the matching panel button', routine)
        # Recovery controls need the same deliberate press as the command itself.
        self.assertIn('including Move panel and Use Terminal, press the center without modifiers', routine)
        self.assertIn('hold for about 200 ms and release in place', routine)
        # A silent transport loss and an accepted but delayed operation can
        # look the same. Only the panel's positive rejection permits another press.
        self.assertIn('newly changes its button', routine)
        self.assertIn('“Not sent ·” with the same step, without Busy', routine)
        self.assertIn('Stop on a second rejection', routine)
        self.assertIn('An unchanged button alone is not proof of rejection', routine)
        self.assertNotIn('in guest Terminal and require', routine)
        for token in ('current-id', 'test-window', 'Reply once', 'title and focus', 'authentication',
                      'Window menu', 'unrelated windows', 'Never grant permissions or sign in',
                      'Stop if the test requests OS permission or authentication',
                      'signed SHA256SUMS', 'https://get.farhelm.io/v1.2.3/install.sh'):
            self.assertIn(token, text)
        # The bell can be empty after a successful Uninstall. Both platforms
        # need the actual notice and the independent snapshot of the peer.
        if 'remote-host-uninstall' in keys:
            self.assertIn('top of the Hosts panel', text)
            self.assertIn('data kept', text)
            self.assertIn('Never repeat Uninstall', text)
            self.assertEqual(text.count('/Users/first/trial/gone'), 1)
        return text

    def test_briefing_precedes_first_issued_batch_only(self):
        """A failed stage must not consume the briefing or create a separate acknowledgment turn."""
        tasks = [{'checks': ['install']}]
        self.run.data['passes'] = {'p0-fresh': {'tasks': tasks}}
        text = self.render(INSTALLER, list(checks(INSTALLER))[:2])
        self.assertLess(text.index('Use only this chat window'), text.index('current-id'))
        self.assertIn('No acknowledgement needed', text)
        tasks.append({'assignment': text})
        later = self.render('fresh', list(checks('fresh')))
        self.assertNotIn('before you start', later)
        self.assertIn('Use only this chat window and this exact Tart guest', later)

    def test_installer(self):
        """Seed on the old app, finish P0 before touching those sessions, and withhold Send."""
        for scope, extra in [('P0', []), ('P1', ['seed'])]:
            keys = [key for key, row in checks(INSTALLER).items() if row['priority'] <= scope]
            text = self.render(INSTALLER, keys)
            expected = ['install', *extra, 'upgrade', 'pending', 'check', 'local', 'remote']
            if extra:
                expected.extend(['before', 'resumed', 'remove', 'removed', 'readded', 'end', 'gone'])
                self.assertIn('OLD SESSIONS UNAVAILABLE', text)
                self.assertIn('even with OK', text)
                self.assertIn('systemd user service and unit', text)
                self.assertIn('before touching either old session', text)
            self.assertEqual(re.findall(r'/Users/first/trial/(\w+)', text), expected)
            for token in ('test-peer', 'chosen-model', '/Users/first', '/home/second'):
                self.assertIn(token, text)
            self.assertNotIn('Send', text)
            self.assertNotIn('Inspect the launch menu', text)
        with self.assertRaises(Refused):
            assignment(self.run, INSTALLER, 'current-id', list(checks(INSTALLER)))

    def test_remote_reconnect(self):
        """Only automatic Linux upgrades can explain the disconnect, even on a guest reused for P2."""
        for pair, keys in [
            (INSTALLER, ['old-fixture', 'remote-supervisor-upgrade']),
            (INSTALLER, ['old-fixture', 'old-sessions', 'remote-supervisor-upgrade']),
            ('upgrade-v1.2.2', list(checks('upgrade-v1.2.2'))),
        ]:
            text = self.render(pair, keys)
            self.assertLess(text.index('waiting for supervisor'), text.index('`pending`'))
            self.assertIn('closed before hello', text)
            self.assertIn('automatic reconnection within the existing time limit', text)
            self.assertIn('Report the message and recovery', text)
        for pair in (FRESH, UPDATER, REMOTE_MAC_PASS, 'fresh'):
            self.assertNotIn('waiting for supervisor', self.render(pair, list(checks(pair))))
        self.assertNotIn('waiting for supervisor', self.render(INSTALLER, ['p2-feedback-send', 'p2-announcements']))

    def test_followup(self):
        """Authorize only one version-specific message, followed by the entire signed feed check."""
        self.run.data['plan']['candidate'] = 'v1.2.3-rc.1'
        text = assignment(self.run, INSTALLER, 'current-id', ['p2-feedback-send', 'p2-announcements'])
        self.assertNotIn('~/', text)
        self.assertIn('[brick-test] v1.2.3-rc.1\n\nThis is an automated release brick test checking that '
                      'this release can send feedback; no action is needed.\n', text)
        self.assertEqual(text.count('Press Send once'), 1)
        self.assertNotIn('/Users/first/trial/', text)
        self.assertEqual(re.findall(r'/Users/first/p2/(\w+)', text), ['feed', 'bell', 'normal'])
        self.assertIn('blank contact', text)
        self.assertIn('Farhelm brick test announcement', text)
        self.assertIn('action is gone', text)
        self.assertLess(text.index('If no delivery'), text.index('`normal`'))

    def test_other_pairs(self):
        """Keep probes on the right side of the UI changes that destroy their evidence."""
        for pair, expected in [
            (FRESH, ['install']),
            (UPDATER, ['install', 'upgrade', 'override', 'pending', 'check']),
            (REMOTE_MAC_PASS, ['install', 'peer', 'end', 'gone']),
            ('fresh', ['install', 'peer', 'local', 'terminal', 'extra', *[f'frame{i}' for i in range(1, 20)]]),
            ('upgrade-v1.2.2', ['install', 'seed', 'upgrade', 'override', 'pending', 'check',
                                'resume', 'reopen', 'done', 'extra']),
        ]:
            with self.subTest(pair=pair):
                keys = list(checks(pair))
                if 'addendum' in keys:
                    keys.append('extra-menu')
                text = self.render(pair, keys)
                self.assertEqual(re.findall(r'/Users/first/trial/(\w+)', text), expected)
                self.assertEqual('Inspect the launch menu' in text, 'addendum' in keys)
                self.assertEqual('extra-menu' in text, 'addendum' in keys)
                self.assertEqual('counter-test-run' in text, pair.startswith('upgrade-'))
                self.assertNotIn('/Users/first/p2/', text)
                if pair == REMOTE_MAC_PASS:
                    self.assertIn('launchd job and plist', text)
                if pair == 'fresh':
                    self.assertEqual(re.findall(r'F([0-9]+)', text), [str(i) for i in range(1, 20)])
                    self.assertNotIn('in Terminal', text.split('Click F1')[1].split('Fallback only')[0])
                for key, row in checks(pair).items():
                    if row['gui']:
                        self.assertTrue(states(pair, key), key)
                        self.assertIn(', '.join(states(pair, key)), text)

    def test_addendum_without_extra_actions(self):
        """The operator still reports coverage when the last adjacent helper records the addendum."""
        for pair in ('fresh', 'upgrade-v1.2.2'):
            text = self.render(pair, list(checks(pair)))
            self.assertIn('Report coverage and gaps', text)
            self.assertNotIn('Run `extra`', text)
            self.assertNotIn('/trial/extra', text)

    def test_shell_paths(self):
        """Quote each guest's own home in commands. Keep folder fields and the addendum literal."""
        self.entry['homes'] = {'local': '/Users/a b', 'remote': '/home/a;id'}
        self.entry['pending_task']['addendum'] = 'Compare ~/trial/install with the notes.'
        pair = 'upgrade-v1.2.2'
        text = assignment(self.run, pair, 'current-id', list(checks(pair)))
        self.assertIn("`'/Users/a b'/trial/install`", text)
        self.assertIn('folder `/Users/a b`', text)
        self.assertIn("`python3 '/home/a;id'/farhelm-brick-test/continuity.py run "
                      "'/home/a;id'/farhelm-brick-test/counter-test-run`", text)
        self.assertIn(self.entry['pending_task']['addendum'], text)

    def test_missing_home(self):
        """P2 must never guess the installer's home or fall back to a typed tilde."""
        del self.entry['homes']
        with self.assertRaisesRegex(Refused, 'guest home'):
            assignment(self.run, INSTALLER, 'current-id', ['p2-feedback-send', 'p2-announcements'])

    def test_bonus_home(self):
        """Do not splice a guest-controlled second line into the operator's instructions."""
        self.entry['homes']['local'] = '/Users/first\nextra'
        with self.assertRaises(Refused):
            assignment(self.run, 'fresh', 'current-id', list(checks('fresh')))
