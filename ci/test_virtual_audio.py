import subprocess
import unittest
from unittest.mock import Mock, call

from virtual_audio import _stop


class AudioCleanupTests(unittest.TestCase):
    def test_waits_for_child_exit(self):
        child = Mock()
        _stop(child)
        self.assertEqual(child.mock_calls, [call.terminate(), call.wait(timeout=10)])

    def test_kills_and_reaps_a_stalled_recorder(self):
        child = Mock()
        child.wait.side_effect = [subprocess.TimeoutExpired("parec", 10), -9]
        _stop(child)
        self.assertEqual(child.mock_calls, [
            call.terminate(), call.wait(timeout=10), call.kill(), call.wait()
        ])
