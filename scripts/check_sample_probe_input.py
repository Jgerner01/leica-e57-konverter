"""Zweck: Fixierte Stichprobeneingaben vor einer späteren E57-Lesung prüfen.
Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner.
"""
import hashlib
import argparse
import json
from collections import Counter
from pathlib import Path, PureWindowsPath

from complete_sample_angles import ROOT, SETUPS, RANGE_HASHES, EXPECTED_SAMPLES

INDEX_FIELDS = ('raw_row', 'raw_column', 'e57_row', 'e57_column')
ALLOWED_STATUS = {'valid', 'missing', 'invalid'}
HEMISPHERES = 2


def reference_key(row, column, width, height):
    """Reproduziert die bestehende Diagnoseabbildung, keine Kalibrierung."""
    if (any(type(v) is not int for v in (row, column, width, height))
            or width <= 0 or height <= 0 or width % HEMISPHERES
            or not 0 <= row < height or not 0 < column < width):
        raise ValueError('Nicht abbildbare Rasterposition')
    middle = width // HEMISPHERES
    return ((middle - column, row) if column <= middle
            else (column - middle, row + height))


def validate_mapping(report, raster_reports):
    """Vergleicht Stichproben mit gespeicherten Rastermetadaten, rein lesend."""
    setup_name = PureWindowsPath(report['source']).name
    matches = [r['report'] for r in raster_reports if r['setup'] == setup_name]
    if len(matches) != 1:
        raise ValueError('Rasterbericht fehlt oder ist mehrdeutig')
    raster = matches[0]
    width = raster['parameters']['vertical_pixels']
    height = raster['parameters']['horizontal_pixels']
    slices = {s['filename']: s for s in raster['slices']}
    if len(slices) != len(raster['slices']):
        raise ValueError('Doppelter Slice im Rasterbericht')
    for sample in report['samples']:
        placement = slices.get(sample['slice'])
        row = sample['raw_row']
        if (placement is None or not placement['row_offset'] <= row
                < placement['row_offset'] + placement['rows']):
            raise ValueError('Stichprobe außerhalb ihres Slice-Zeilenbereichs')
        expected = reference_key(row, sample['raw_column'], width, height)
        if expected != (sample['e57_row'], sample['e57_column']):
            raise ValueError('E57-Rasterabbildung widersprüchlich')
    return report


def validate_report(report, expected_count=EXPECTED_SAMPLES):
    """Prüft Struktur ohne Auswahl, Sortierung oder Änderung der Stichproben."""
    for field in ('source', 'reference'):
        if not isinstance(report.get(field), str) or not report[field]:
            raise ValueError('Quelle oder Referenz fehlt')
    samples = report.get('samples')
    if (not isinstance(samples, list) or len(samples) != expected_count
            or report.get('sample_count') != expected_count):
        raise ValueError('Unerwartete Stichprobenzahl')
    raw_keys, reference_keys = set(), set()
    for sample in samples:
        if not isinstance(sample, dict):
            raise ValueError('Ungültige Stichprobe')
        if not isinstance(sample.get('slice'), str) or not sample['slice']:
            raise ValueError('Slice fehlt')
        for field in INDEX_FIELDS:
            value = sample.get(field)
            if type(value) is not int or value < 0:
                raise ValueError('Ungültiger Rasterindex')
        if sample.get('status') not in ALLOWED_STATUS:
            raise ValueError('Unbekannter Referenzstatus')
        raw_key = (sample['slice'], sample['raw_row'], sample['raw_column'])
        reference_key = (sample['e57_row'], sample['e57_column'])
        if raw_key in raw_keys or reference_key in reference_keys:
            raise ValueError('Doppelte Roh- oder E57-Rasteridentität')
        raw_keys.add(raw_key)
        reference_keys.add(reference_key)
    return report


def load_fixed_report(path, expected_hash):
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != expected_hash:
        raise ValueError('Fixierter Distanzbericht wurde verändert')
    return validate_report(json.loads(data))


def write_probe_input(output, reports):
    """Schreibt geprüfte Eingaben unverändert; vorhandene Dateien bleiben erhalten."""
    payload = {'geometry_verified': False, 'reports': reports}
    encoded = json.dumps(payload, ensure_ascii=False, indent=2, allow_nan=False) + '\n'
    with output.open('x', encoding='utf-8') as stream:
        stream.write(encoded)


def prepare_probe_input(output=None):
    """Prüft alle Quellen vor jeder Ausgabe; keine E57-Lesung."""
    raster_reports = json.loads((ROOT / 'docs/raster-report.json').read_text(encoding='utf-8-sig'))
    reports = []
    for setup, expected_hash in zip(SETUPS, RANGE_HASHES):
        report = load_fixed_report(ROOT / 'docs' / f'attribute-ranges-{setup}.json',
                                   expected_hash)
        validate_mapping(report, raster_reports)
        reports.append({'setup': setup, 'input_sha256': expected_hash, 'report': report})
        counts = Counter(sample['status'] for sample in report['samples'])
        print(f'{setup}: {len(report["samples"])} Positionen geprüft; Status: {dict(counts)}')
    if output is not None:
        write_probe_input(output, reports)
    return reports


def load_probe_input(path):
    """Prüft die Übergabe erneut gegen fixierte Quellen, nicht nur Herkunftsfelder."""
    payload = json.loads(path.read_text(encoding='utf-8'))
    reports = prepare_probe_input()
    expected = {'geometry_verified': False, 'reports': reports}
    # Serialisierter Vergleich unterscheidet auch boolesche Werte von Zahlen.
    def canonical(value):
        return json.dumps(value, sort_keys=True, ensure_ascii=False, allow_nan=False)
    if canonical(payload) != canonical(expected):
        raise ValueError('Übergabe stimmt nicht mit den fixierten Quellen überein')
    return payload


def main():
    parser = argparse.ArgumentParser(description='Fixierte Probe-Reader-Eingabe prüfen.')
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--output', type=Path, help='Neue Übergabedatei; vorhandene Dateien bleiben erhalten.')
    mode.add_argument('--input', type=Path, help='Vorhandene Übergabe erneut gegen fixierte Quellen prüfen.')
    args = parser.parse_args()
    if args.input is not None:
        load_probe_input(args.input)
    else:
        prepare_probe_input(args.output)
    print('Nur Eingangsprüfung; keine E57-Lesung, Geometrie- oder Exportfreigabe.')


if __name__ == '__main__':
    main()
