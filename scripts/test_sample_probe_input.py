"""Zweck: Gegenproben für die fixierte Probe-Reader-Eingabe.
Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner.
"""
import unittest
import json
from copy import deepcopy
from unittest.mock import Mock
from unittest.mock import patch
from pathlib import Path
from tempfile import TemporaryDirectory

from check_sample_probe_input import (
    ROOT, SETUPS, RANGE_HASHES, load_fixed_report, validate_report,
    reference_key, validate_mapping,
    prepare_probe_input, load_probe_input,
)


class SampleProbeInputTests(unittest.TestCase):
    def test_reload_preserves_handoff(self):
        with TemporaryDirectory() as directory:
            output = Path(directory) / 'probe.json'
            prepare_probe_input(output)
            saved = output.read_bytes()
            self.assertEqual(load_probe_input(output), json.loads(saved))
            self.assertEqual(output.read_bytes(), saved)

    def test_reload_rejects_modified_handoff(self):
        original = {'geometry_verified': False, 'reports': prepare_probe_input()}
        mutations = []
        for field, value in (('setup', '005'), ('input_sha256', 'falsch')):
            changed = deepcopy(original)
            changed['reports'][0][field] = value
            mutations.append(changed)
        for value in (True, 0):
            changed = deepcopy(original)
            changed['geometry_verified'] = value
            mutations.append(changed)
        changed = deepcopy(original)
        changed['reports'].reverse()
        mutations.append(changed)
        changed = deepcopy(original)
        changed['reports'][0]['report']['samples'].reverse()
        mutations.append(changed)
        changed = deepcopy(original)
        changed['reports'][0]['report']['samples'][0]['status'] = 'invalid'
        mutations.append(changed)
        changed = deepcopy(original)
        changed['reports'].pop()
        mutations.append(changed)
        for index, changed in enumerate(mutations):
            path = Mock()
            path.read_text.return_value = json.dumps(changed)
            with self.subTest(case=index), self.assertRaises(ValueError):
                load_probe_input(path)

    def test_reload_checks_sources_again(self):
        path = Mock()
        path.read_text.return_value = '{}'
        for validator in ('load_fixed_report', 'validate_mapping'):
            with self.subTest(validator=validator), patch(
                    'check_sample_probe_input.' + validator,
                    side_effect=ValueError('Gezielte Quellenänderung')):
                with self.assertRaisesRegex(ValueError, 'Quellenänderung'):
                    load_probe_input(path)

    def test_handoff_preserves_reports_and_refuses_overwrite(self):
        with TemporaryDirectory() as directory:
            output = Path(directory) / 'probe.json'
            reports = prepare_probe_input(output)
            saved = output.read_bytes()
            payload = json.loads(saved)
            self.assertFalse(payload['geometry_verified'])
            self.assertEqual(payload['reports'], reports)
            self.assertEqual([r['setup'] for r in reports], list(SETUPS))
            for entry, expected_hash in zip(reports, RANGE_HASHES):
                original = load_fixed_report(
                    ROOT / 'docs' / f'attribute-ranges-{entry["setup"]}.json', expected_hash)
                self.assertEqual(entry['report'], original)
                self.assertEqual(entry['input_sha256'], expected_hash)
            with self.assertRaises(FileExistsError):
                prepare_probe_input(output)
            self.assertEqual(output.read_bytes(), saved)

    def test_failed_validation_creates_no_handoff(self):
        for validator in ('load_fixed_report', 'validate_mapping'):
            with self.subTest(validator=validator), TemporaryDirectory() as directory:
                output = Path(directory) / 'probe.json'
                with patch('check_sample_probe_input.' + validator,
                           side_effect=ValueError('Gezielte Gegenprobe')):
                    with self.assertRaises(ValueError):
                        prepare_probe_input(output)
                self.assertFalse(output.exists())

    def test_mapping_boundaries(self):
        self.assertEqual(reference_key(0, 1, 100, 30), (49, 0))
        self.assertEqual(reference_key(29, 50, 100, 30), (0, 29))
        self.assertEqual(reference_key(0, 51, 100, 30), (1, 30))
        self.assertEqual(reference_key(29, 99, 100, 30), (49, 59))
        for args in ((0, 0, 100, 30), (0, 100, 100, 30),
                     (30, 1, 100, 30), (-1, 1, 100, 30),
                     (0, 1, 99, 30), (True, 1, 100, 30)):
            with self.subTest(args=args), self.assertRaises(ValueError):
                reference_key(*args)

    def test_saved_mapping_and_mutations(self):
        rasters = json.loads((ROOT / 'docs/raster-report.json').read_text(encoding='utf-8-sig'))
        before = deepcopy(self.report)
        self.assertIs(validate_mapping(self.report, rasters), self.report)
        self.assertEqual(self.report, before)
        for mutation in ({'e57_row': 1}, {'e57_column': 1},
                         {'raw_row': 600}, {'slice': 'unbekannt.scan'}):
            changed = deepcopy(self.report)
            changed['samples'][0].update(mutation)
            with self.subTest(mutation=mutation), self.assertRaises(ValueError):
                validate_mapping(changed, rasters)

    def setUp(self):
        self.report = load_fixed_report(
            ROOT / 'docs' / f'attribute-ranges-{SETUPS[0]}.json', RANGE_HASHES[0])

    def test_preserves_every_sample_and_order(self):
        before = deepcopy(self.report)
        self.assertIs(validate_report(self.report), self.report)
        self.assertEqual(self.report, before)

    def test_rejects_modified_file_before_parsing(self):
        path = Mock()
        path.read_bytes.return_value = b'kein JSON'
        with self.assertRaisesRegex(ValueError, 'verändert'):
            load_fixed_report(path, RANGE_HASHES[0])

    def test_rejects_duplicate_indices_and_invalid_fields(self):
        mutations = [
            {'e57_row': self.report['samples'][0]['e57_row'],
             'e57_column': self.report['samples'][0]['e57_column']},
            {key: self.report['samples'][0][key]
             for key in ('slice', 'raw_row', 'raw_column')},
            {'raw_row': -1}, {'e57_column': True}, {'raw_column': 1.5},
            {'status': 'unknown'}, {'slice': ''},
        ]
        for mutation in mutations:
            with self.subTest(mutation=mutation):
                changed = deepcopy(self.report)
                changed['samples'][1].update(mutation)
                with self.assertRaises(ValueError):
                    validate_report(changed)

    def test_rejects_omitted_sample(self):
        self.report['samples'].pop()
        with self.assertRaises(ValueError):
            validate_report(self.report)


if __name__ == '__main__':
    unittest.main()
