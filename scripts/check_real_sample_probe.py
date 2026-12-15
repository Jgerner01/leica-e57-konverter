"""Zweck: Eine reale E57-Referenz gegen fixierte Stichproben prüfen.
Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner.
"""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import subprocess
import time

from check_sample_probe_input import prepare_probe_input, load_probe_input
from sample_probe_results import copy_attribute_types, merge_probe_results

ROOT = Path(__file__).resolve().parents[1]
TIMEOUT_SECONDS = 90


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--setup', choices=('001', '005', '009'), required=True)
    parser.add_argument('--reader-profile', choices=('debug', 'release'),
                        default='debug', help='Build-Profil des vorhandenen Lesers')
    args = parser.parse_args()
    executable = ROOT / 'target' / args.reader_profile / 'examples/sample_attribute_probe.exe'
    if not executable.is_file():
        parser.error(f'Leser nicht vorhanden: {executable}')
    output = ROOT / 'target' / f'real-probe-{args.setup}-{time.time_ns()}'
    output.mkdir()
    input_path = output / 'input.json'
    prepare_probe_input(input_path)
    payload = load_probe_input(input_path)
    entry = next(item for item in payload['reports'] if item['setup'] == args.setup)
    report = entry['report']
    positions = [[s['e57_row'], s['e57_column']] for s in report['samples']]
    started = time.monotonic()
    try:
        process = subprocess.run(
            [str(executable), report['reference'], '--positions-stdin'],
            input=json.dumps(positions), capture_output=True, text=True,
            encoding='utf-8', timeout=TIMEOUT_SECONDS, check=True, shell=False)
    except subprocess.TimeoutExpired as error:
        # Teilantworten sind kein Ergebnis; Fortschritt separat für die Diagnose erhalten.
        progress = error.stderr
        if isinstance(progress, bytes):
            progress = progress.decode('utf-8', errors='replace')
        diagnostic = {
            'status': 'timeout', 'setup': args.setup, 'reference': report['reference'],
            'executable_path': str(executable), 'reader_profile': args.reader_profile,
            'executable_sha256': hashlib.sha256(executable.read_bytes()).hexdigest(),
            'input_sha256': entry['input_sha256'], 'timeout_seconds': TIMEOUT_SECONDS,
            'elapsed_seconds': time.monotonic() - started,
            'stderr': progress, 'geometry_verified': False,
        }
        diagnostic_path = output / 'timeout.json'
        with diagnostic_path.open('x', encoding='utf-8') as stream:
            json.dump(diagnostic, stream, ensure_ascii=False, indent=2, allow_nan=False)
            stream.write('\n')
        raise ValueError(f'E57-Leser überschreitet Zeitlimit; Diagnose: {diagnostic_path}') from error
    response = json.loads(process.stdout)
    if set(response) != {'cells', 'xyz_attribute_types'}:
        raise ValueError('Unerwartete Leserantwort')
    attributes = copy_attribute_types(response['xyz_attribute_types'])
    result = merge_probe_results(report, response['cells'])
    result.update(setup=args.setup, reference=report['reference'],
                  executable_path=str(executable), reader_profile=args.reader_profile,
                  input_sha256=entry['input_sha256'], xyz_attribute_types=attributes,
                  executable_sha256=hashlib.sha256(executable.read_bytes()).hexdigest(),
                  elapsed_seconds=time.monotonic() - started)
    result_path = output / 'result.json'
    with result_path.open('x', encoding='utf-8') as stream:
        json.dump(result, stream, ensure_ascii=False, indent=2, allow_nan=False)
        stream.write('\n')
    print(json.dumps({'result_path': str(result_path),
                      'samples': len(result['samples']),
                      'status': dict(Counter(s['reference_status'] for s in result['samples'])),
                      'xyz_attribute_types': attributes,
                      'elapsed_seconds': result['elapsed_seconds'],
                      'geometry_verified': False}, ensure_ascii=False, indent=2))


if __name__ == '__main__':
    main()
