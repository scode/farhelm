"""Check the whole operator handoff without starting a trial or contacting a guest."""

import re
from types import SimpleNamespace
import unittest

from control import Refused
from trial_assignment import assignment
from trial_guest import FRESH, INSTALLER, UPDATER


class Assignment(unittest.TestCase):
    """The instructions must be actionable without a coordinator between commands."""

    def setUp(self):
        """Use different destinations and homes so a swapped host is observable."""
        self.entry = dict(previous='v1.2.2', guests={'mac': {'name': 'trial-window'}},
                          ssh={'alias': 'trial-peer'}, homes={'local': '/Users/first', 'remote': '/home/second'})
        profile = SimpleNamespace(values={'guest_tester': {'settings': {'model': 'chosen-model'}}})
        self.run = SimpleNamespace(selected=lambda pair: self.entry, profile=profile,
                                   data={'plan': {'candidate': 'v1.2.3'}})

    def test_pair_boundaries(self):
        """A fresh install must never solicit provisioning, and discovery must never lead to agents."""
        for pair, commands in [(FRESH, ['install']),
                               (UPDATER, ['install', 'upgrade', 'override', 'pending', 'check']),
                               (INSTALLER, ['install', 'upgrade', 'pending', 'check', 'local', 'remote'])]:
            with self.subTest(pair=pair):
                text = assignment(self.run, pair, 'current-task')
                self.assertNotIn("~/", text)
                self.assertEqual(re.findall(r'/Users/first/trial/([a-z]+)', text), commands)
                for required in ('current-task', 'trial-window', 'https://get.farhelm.io/v1.2.3/install.sh',
                                 'signed SHA256SUMS', 'Reply once', 'Never repeat', 'authentication prompt'):
                    self.assertIn(required, text)
                self.assertEqual('trial-peer' in text, pair == INSTALLER)
                self.assertEqual('Codex' in text, pair == INSTALLER)
                self.assertEqual('Check for updates' in text, pair == UPDATER)
                self.assertEqual('https://get.farhelm.io/v1.2.2/install.sh' in text, pair != FRESH)

    def test_distinct_launches(self):
        """Keep the two questions on their own hosts and behind the readiness signals."""
        text = assignment(self.run, INSTALLER, 'upgrade-example')
        markers = ['trial-peer', 'INSTALLED WHILE RUNNING', 'READY TO RESTART', 'automatic return',
                   'READY FOR AGENT TESTS', 'chosen-model', 'Initial prompt blank', 'folder `/Users/first`',
                   '6 times 7', 'READY FOR REMOTE AGENT', '/home/second', '6 times 8', 'AGENTS VERIFIED']
        self.assertIn('4 minutes total', text)
        self.assertIn('visible terminal after a blank Initial prompt', text.split('Reply here')[-1])
        positions = [text.index(marker) for marker in markers]
        self.assertEqual(positions, sorted(positions))

    def test_override_is_conditional(self):
        """The old app may discover the release ordinarily by the time the operator acts."""
        text = assignment(self.run, UPDATER, 'updater-example')
        for marker in ('ORDINARY', 'QUIT FOR OVERRIDE', 'OVERRIDE ACTIVE', 'exact latest after override',
                       'RESTART VERIFIED', 'No manual install'):
            self.assertIn(marker, text)

    def test_guest_home_cannot_add_instructions(self):
        """A path returned by the peer cannot open another line in the handoff."""
        self.entry['homes']['remote'] = '/home/second\nextra'
        with self.assertRaisesRegex(Refused, 'guest home'):
            assignment(self.run, INSTALLER, 'upgrade-example')
