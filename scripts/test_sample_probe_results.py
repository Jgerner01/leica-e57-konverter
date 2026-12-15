"""Zweck: Ergebniszuordnung mit synthetischen E57-Zellen prüfen.
Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner.
"""
from copy import deepcopy
import unittest
import json
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import Mock, patch

from check_sample_probe_input import prepare_probe_input
from sample_probe_results import (copy_attribute_types, merge_probe_results,
                                  run_probe, run_process_probe)


class ProbeResultsTests(unittest.TestCase):
    def test_timeout_preserves_progress_without_accepting_partial_result(self):
        payload = {'reports': [{'setup': 'synthetisch', 'input_sha256': 'synthetisch',
                                'report': self.report}]}
        progress = 'Fortschritt: 1000000/60222008; vollständig=false\n'
        cases = [(progress, progress), (progress.encode('utf-8'), progress),
                 (None, 'Keine Fortschrittsmeldung empfangen.'),
                 (b'', 'Keine Fortschrittsmeldung empfangen.'),
                 (b'Fortschritt: \xc3', 'Fortschritt: \ufffd')]
        timeout = 0.1
        for stderr, expected in cases:
            error = subprocess.TimeoutExpired('Leser', timeout,
                                              output=b'{"cells":', stderr=stderr)
            with self.subTest(stderr=stderr), \
                    patch('sample_probe_results.load_probe_input', return_value=payload), \
                    patch('sample_probe_results.subprocess.run', side_effect=error) as process, \
                    patch('sample_probe_results.merge_probe_results') as merge:
                with self.assertRaises(ValueError) as caught:
                    run_process_probe(None, 'Leser.exe', timeout=timeout)
                self.assertIn(expected, str(caught.exception))
                self.assertIn(self.report['reference'], str(caught.exception))
                self.assertIn(f'({timeout} s)', str(caught.exception))
                self.assertIs(caught.exception.__cause__, error)
                self.assertEqual(error.stderr, stderr)
                process.assert_called_once()
                merge.assert_not_called()

    def test_process_adapter_preserves_request_and_checks_status(self):
        attributes = {name: {'kind': 'Double', 'min': None, 'max': None}
                      for name in ('cartesianX', 'cartesianY', 'cartesianZ')}
        payload = {'reports': [{'setup': 'synthetisch', 'input_sha256': 'synthetisch',
                                'report': self.report}]}
        response = {'cells': self.cells, 'xyz_attribute_types': attributes}
        executable = Path('Pfad mit Leerzeichen/Leser.exe')
        original = deepcopy(payload)
        with patch('sample_probe_results.load_probe_input', return_value=payload), \
                patch('sample_probe_results.subprocess.run') as process:
            process.return_value = subprocess.CompletedProcess(
                [], 0, json.dumps(response), '')
            result = run_process_probe(None, executable)
            args, kwargs = process.call_args
            self.assertEqual(args[0], [str(executable), self.report['reference'],
                                       '--positions-stdin'])
            self.assertEqual(json.loads(kwargs['input']), [[0, 0], [1, 0], [2, 0]])
            self.assertIs(kwargs['shell'], False)
            self.assertGreater(kwargs['timeout'], 0)
            self.assertEqual(result['reports'][0]['result']['xyz_attribute_types'], attributes)
            self.assertEqual(result['reports'][0]['result']['samples'],
                             merge_probe_results(self.report, self.cells)['samples'])
            self.assertIs(result['geometry_verified'], False)
            response['cells'] = self.cells[:1]
            process.return_value.stdout = json.dumps(response)
            with self.assertRaisesRegex(ValueError, 'Stichprobenstatus'):
                run_process_probe(None, executable)
        self.assertEqual(payload, original)

    def test_process_failures_and_invalid_handoff(self):
        payload = {'reports': [{'setup': 'synthetisch', 'input_sha256': 'synthetisch',
                                'report': self.report}]}
        failures = [subprocess.CompletedProcess([], 1, '{}', 'Lesefehler'),
                    subprocess.CompletedProcess([], 0, 'kein JSON', ''),
                    subprocess.CompletedProcess([], 0, '[]', ''),
                    subprocess.CompletedProcess([], 0, '{"cells":null}', '')]
        with patch('sample_probe_results.load_probe_input', return_value=payload), \
                patch('sample_probe_results.subprocess.run') as process:
            for failure in failures:
                process.return_value = failure
                with self.subTest(failure=failure), self.assertRaises(ValueError):
                    run_process_probe(None, 'Leser.exe')
            for error in (OSError('nicht vorhanden'), subprocess.TimeoutExpired('Leser', 1)):
                process.side_effect = error
                with self.subTest(error=error), self.assertRaises(ValueError):
                    run_process_probe(None, 'Leser.exe')
        with patch('sample_probe_results.load_probe_input', side_effect=ValueError('Eingabe')), \
                patch('sample_probe_results.subprocess.run') as process:
            with self.assertRaisesRegex(ValueError, 'Eingabe'):
                run_process_probe(None, 'Leser.exe')
            process.assert_not_called()

    def test_optional_float_bounds_survive_reader_and_json(self):
        for kind in ('Single', 'Double'):
            for minimum, maximum in ((None, None), (None, 10.0), (-10.0, None)):
                with self.subTest(kind=kind, minimum=minimum, maximum=maximum):
                    attributes = {name: {'kind': kind, 'min': minimum, 'max': maximum}
                                  for name in ('cartesianX', 'cartesianY', 'cartesianZ')}
                    original = deepcopy(attributes)
                    payload = {'reports': [{'setup': 'synthetisch',
                                            'input_sha256': 'synthetisch',
                                            'report': self.report}]}
                    with patch('sample_probe_results.load_probe_input', return_value=payload):
                        result = run_probe(None, lambda report: {
                            'cells': self.cells, 'xyz_attribute_types': attributes})
                    output = result['reports'][0]['result']
                    self.assertEqual(json.loads(json.dumps(output))['xyz_attribute_types'],
                                     original)
                    self.assertEqual(output['samples'],
                                     merge_probe_results(self.report, self.cells)['samples'])
                    self.assertIs(result['geometry_verified'], False)
                    self.assertIs(output['geometry_verified'], False)
                    output['xyz_attribute_types']['cartesianX']['min'] = 0
                    self.assertEqual(attributes, original)

    def test_optional_bounds_do_not_weaken_validation(self):
        for kind in ('Single', 'Double', 'Integer', 'ScaledInteger'):
            invalid_bounds = [(True, None), (None, False), ('0', None),
                              (None, float('nan')), (float('inf'), None),
                              (None, float('-inf')), (10.0, -10.0)]
            if kind in ('Integer', 'ScaledInteger'):
                invalid_bounds += [(None, None), (None, 10), (-10, None)]
            for minimum, maximum in invalid_bounds:
                with self.subTest(kind=kind, minimum=minimum, maximum=maximum):
                    attribute = {'kind': kind, 'min': minimum, 'max': maximum}
                    if kind == 'ScaledInteger':
                        attribute.update(scale=0.001, offset=0)
                    attributes = {name: deepcopy(attribute)
                                  for name in ('cartesianX', 'cartesianY', 'cartesianZ')}
                    with self.assertRaisesRegex(ValueError, 'Typgrenzen'):
                        copy_attribute_types(attributes)
        for field in ('min', 'max'):
            attributes = {name: {'kind': 'Double', 'min': None, 'max': None}
                          for name in ('cartesianX', 'cartesianY', 'cartesianZ')}
            del attributes['cartesianX'][field]
            with self.assertRaisesRegex(ValueError, 'Unvollständige'):
                copy_attribute_types(attributes)

    def test_structured_reader_preserves_types_separately(self):
        attributes = {
            'cartesianX': {'kind': 'Single', 'min': -10.0, 'max': 10.0},
            'cartesianY': {'kind': 'Double', 'min': -10.0, 'max': 10.0},
            'cartesianZ': {'kind': 'ScaledInteger', 'min': -100, 'max': 100,
                           'scale': 0.001, 'offset': 1.25}}
        original = deepcopy(attributes)
        payload = {'reports': [{'setup': 'synthetisch', 'input_sha256': 'synthetisch',
                                'report': self.report}]}
        with patch('sample_probe_results.load_probe_input', return_value=payload):
            result = run_probe(None, lambda report: {
                'cells': iter(self.cells), 'xyz_attribute_types': attributes})
        output = result['reports'][0]['result']
        self.assertEqual(output['xyz_attribute_types'], original)
        self.assertEqual(output['samples'][0]['reference_xyz_m'], [1.125, -2.25, 3.5])
        self.assertFalse(output['geometry_verified'])
        output['xyz_attribute_types']['cartesianZ']['scale'] = 1
        self.assertEqual(attributes, original)

    def test_invalid_attribute_metadata_rejected(self):
        valid = {name: {'kind': 'Integer', 'min': -10, 'max': 10}
                 for name in ('cartesianX', 'cartesianY', 'cartesianZ')}
        self.assertEqual(copy_attribute_types(valid), valid)
        changes = [{'kind': 'Unknown'}, {'min': True}, {'min': 11},
                   {'min': 0.5}, {'kind': 'Double', 'max': float('nan')},
                   {'kind': 'ScaledInteger'},
                   {'kind': 'ScaledInteger', 'scale': 0, 'offset': 0},
                   {'kind': 'ScaledInteger', 'scale': 0.001, 'offset': float('inf')}]
        for change in changes:
            attributes = deepcopy(valid)
            attributes['cartesianX'].update(change)
            with self.subTest(change=change), self.assertRaises(ValueError):
                copy_attribute_types(attributes)
        for attributes in (None, {}, {'cartesianX': valid['cartesianX']}):
            with self.subTest(attributes=attributes), self.assertRaises(ValueError):
                copy_attribute_types(attributes)

    def test_verified_handoff_runs_in_order_and_isolates_reader_changes(self):
        with TemporaryDirectory() as directory:
            path = Path(directory) / 'probe.json'
            reports = prepare_probe_input(path)
            saved = path.read_bytes()
            calls = []

            def read_cells(report):
                calls.append(report['reference'])
                cells = [{'e57_row': s['e57_row'], 'e57_column': s['e57_column'],
                          'status': s['status'],
                          'reference_xyz_m': [1.125, -2.25, 3.5]
                          if s['status'] == 'valid' else None}
                         for s in reversed(report['samples']) if s['status'] != 'missing']
                report['samples'].clear()
                return iter(cells)

            result = run_probe(path, read_cells)
            self.assertIs(result['geometry_verified'], False)
            self.assertEqual(calls, [e['report']['reference'] for e in reports])
            for entry, original in zip(result['reports'], reports):
                self.assertEqual(entry['setup'], original['setup'])
                self.assertEqual(entry['input_sha256'], original['input_sha256'])
                self.assertEqual([s['sample'] for s in entry['result']['samples']],
                                 original['report']['samples'])
                self.assertIs(entry['result']['geometry_verified'], False)
                self.assertIsNone(entry['result']['xyz_attribute_types'])
            self.assertEqual(path.read_bytes(), saved)

    def test_handoff_failure_prevents_reader_call(self):
        path, reader = Mock(), Mock()
        path.read_text.return_value = json.dumps({'geometry_verified': True, 'reports': []})
        with self.assertRaises(ValueError):
            run_probe(path, reader)
        reader.assert_not_called()
        with patch('check_sample_probe_input.load_fixed_report',
                   side_effect=ValueError('Gezielte Quellenänderung')):
            with self.assertRaisesRegex(ValueError, 'Quellenänderung'):
                run_probe(path, reader)
        reader.assert_not_called()

    def setUp(self):
        self.report = {'source': 'synthetisch', 'reference': 'synthetisch.e57',
                       'sample_count': 3, 'samples': [
            {'slice': 'slice', 'raw_row': i, 'raw_column': 1,
             'e57_row': i, 'e57_column': 0, 'status': status}
            for i, status in enumerate(('valid', 'missing', 'invalid'))]}
        self.cells = [
            {'e57_row': 2, 'e57_column': 0, 'status': 'invalid', 'reference_xyz_m': None},
            {'e57_row': 0, 'e57_column': 0, 'status': 'valid',
             'reference_xyz_m': [1.125, -2.25, 3.5]}]

    def test_order_values_and_inputs_preserved(self):
        original = deepcopy((self.report, self.cells))
        result = merge_probe_results(self.report, iter(self.cells))
        self.assertIs(result['geometry_verified'], False)
        self.assertEqual([r['sample'] for r in result['samples']], self.report['samples'])
        self.assertEqual(result['samples'][0]['reference_xyz_m'], [1.125, -2.25, 3.5])
        self.assertIsNone(result['samples'][1]['reference_xyz_m'])
        result['samples'][0]['sample']['status'] = 'geändert'
        result['samples'][0]['reference_xyz_m'][0] = 9
        self.assertEqual((self.report, self.cells), original)

    def test_duplicate_unknown_and_missing_valid_rejected(self):
        for cells in (self.cells + [self.cells[0]], self.cells[:1],
                      self.cells + [dict(self.cells[0], e57_row=99)]):
            with self.subTest(cells=cells), self.assertRaises(ValueError):
                merge_probe_results(self.report, cells)

    def test_status_index_and_coordinates_rejected(self):
        changes = [{'status': 'missing'}, {'status': 'invalid', 'reference_xyz_m': None},
                   {'e57_row': False}]
        changes += [{'reference_xyz_m': point} for point in
                    (None, [0, 0, 0], [1, 2], [True, 2, 3],
                     [float('nan'), 2, 3], [float('inf'), 2, 3])]
        for change in changes:
            cells = deepcopy(self.cells)
            cells[1].update(change)
            with self.subTest(change=change), self.assertRaises(ValueError):
                merge_probe_results(self.report, cells)


if __name__ == '__main__':
    unittest.main()
