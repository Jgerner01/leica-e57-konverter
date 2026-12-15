"""Zweck: Timeout-Artefakte des Einzelreferenz-Prüflaufs synthetisch prüfen.
Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner.
"""
import hashlib
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import check_real_sample_probe as probe


class RealProbeTests(unittest.TestCase):
    def test_timeout_artifact_without_result_or_retry(self):
        cases = [('Fortschritt', 'Fortschritt'), (b'Fortschritt', 'Fortschritt'),
                 (b'Ende: \xc3', 'Ende: \ufffd'), (None, None), (b'', '')]
        for stderr, expected in cases:
            with self.subTest(stderr=stderr), TemporaryDirectory() as directory:
                root = Path(directory)
                executable = root / 'target/debug/examples/sample_attribute_probe.exe'
                executable.parent.mkdir(parents=True)
                executable.write_bytes(b'synthetischer Leser')
                report = {'reference': 'synthetisch.e57',
                          'samples': [{'e57_row': 1, 'e57_column': 2}]}
                payload = {'reports': [{'setup': '005', 'input_sha256': 'synthetisch',
                                        'report': report}]}
                error = subprocess.TimeoutExpired('Leser', probe.TIMEOUT_SECONDS,
                                                  output=b'{"cells":', stderr=stderr)
                with patch.object(probe, 'ROOT', root), \
                        patch('sys.argv', ['probe', '--setup', '005']), \
                        patch.object(probe, 'prepare_probe_input'), \
                        patch.object(probe, 'load_probe_input', return_value=payload), \
                        patch.object(probe.subprocess, 'run', side_effect=error) as process, \
                        patch.object(probe, 'merge_probe_results') as merge:
                    with self.assertRaises(ValueError) as caught:
                        probe.main()
                artifacts = list(root.glob('target/real-probe-*/timeout.json'))
                self.assertEqual(len(artifacts), 1)
                diagnostic = json.loads(artifacts[0].read_text(encoding='utf-8'))
                self.assertEqual(diagnostic['stderr'], expected)
                self.assertEqual(diagnostic['status'], 'timeout')
                self.assertEqual(diagnostic['setup'], '005')
                self.assertEqual(diagnostic['reference'], report['reference'])
                self.assertEqual(diagnostic['input_sha256'], 'synthetisch')
                self.assertEqual(diagnostic['executable_sha256'],
                                 hashlib.sha256(executable.read_bytes()).hexdigest())
                self.assertEqual(diagnostic['reader_profile'], 'debug')
                self.assertEqual(diagnostic['timeout_seconds'], probe.TIMEOUT_SECONDS)
                self.assertGreaterEqual(diagnostic['elapsed_seconds'], 0)
                self.assertIs(diagnostic['geometry_verified'], False)
                self.assertFalse((artifacts[0].parent / 'result.json').exists())
                self.assertIs(caught.exception.__cause__, error)
                self.assertIn(str(artifacts[0]), str(caught.exception))
                process.assert_called_once()
                merge.assert_not_called()


if __name__ == '__main__':
    unittest.main()
