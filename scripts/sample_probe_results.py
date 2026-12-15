"""Zweck: E57-Probeergebnisse ohne Änderung der festen Stichprobe zuordnen.
Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner.
"""
from copy import deepcopy
from math import isfinite
import json
import subprocess

from check_sample_probe_input import load_probe_input, validate_report

XYZ_DIMENSIONS = 3
XYZ_ATTRIBUTES = ('cartesianX', 'cartesianY', 'cartesianZ')
ATTRIBUTE_KINDS = {'Single', 'Double', 'Integer', 'ScaledInteger'}
PROBE_TIMEOUT_SECONDS = 60


def run_process_probe(path, executable, timeout=PROBE_TIMEOUT_SECONDS):
    """Verbindet die erneut geprüfte Übergabe mit der vorhandenen Rust-CLI.

    Startet kein Build; executable muss auf das bereits gebaute Programm zeigen.
    Der Zeitrahmen gilt je Referenzdatei. Es werden keine Berichte geschrieben.
    """
    def read_cells(report):
        positions = [[s['e57_row'], s['e57_column']] for s in report['samples']]
        try:
            process = subprocess.run(
                [str(executable), report['reference'], '--positions-stdin'],
                input=json.dumps(positions, allow_nan=False), capture_output=True,
                text=True, encoding='utf-8', shell=False, timeout=timeout,
                check=False)
        except subprocess.TimeoutExpired as error:
            # Timeout-Ausgaben können trotz text=True Bytes und unvollständiges UTF-8 sein.
            progress = error.stderr
            if isinstance(progress, bytes):
                progress = progress.decode('utf-8', errors='replace')
            progress = progress or 'Keine Fortschrittsmeldung empfangen.'
            raise ValueError(
                f'E57-Leser überschreitet Zeitlimit ({timeout} s): {report["reference"]}\n'
                f'Unvollständiger Leserfortschritt (stderr):\n{progress}') from error
        except OSError as error:
            raise ValueError(f'E57-Leser konnte nicht ausgeführt werden: {error}') from error
        if process.returncode != 0:
            raise ValueError(f'E57-Leser fehlgeschlagen: {process.stderr.strip()}')
        try:
            response = json.loads(process.stdout)
        except json.JSONDecodeError as error:
            raise ValueError('E57-Leser liefert kein gültiges JSON') from error
        if (not isinstance(response, dict)
                or set(response) != {'cells', 'xyz_attribute_types'}
                or not isinstance(response['cells'], list)):
            raise ValueError('Ungültige strukturierte Prozessantwort')
        return response

    return run_probe(path, read_cells)


def copy_attribute_types(attributes):
    """Prüft Leser-Metadaten strukturell, ohne ein Koordinatenraster abzuleiten."""
    if not isinstance(attributes, dict) or set(attributes) != set(XYZ_ATTRIBUTES):
        raise ValueError('XYZ-Attributtypen fehlen oder sind unvollständig')
    for attribute in attributes.values():
        if not isinstance(attribute, dict) or attribute.get('kind') not in ATTRIBUTE_KINDS:
            raise ValueError('Unbekannter XYZ-Attributtyp')
        kind = attribute['kind']
        fields = {'kind', 'min', 'max'}
        if kind == 'ScaledInteger':
            fields |= {'scale', 'offset'}
        if set(attribute) != fields:
            raise ValueError('Unvollständige XYZ-Typmetadaten')
        bounds = [attribute['min'], attribute['max']]
        if kind in ('Integer', 'ScaledInteger'):
            valid = all(type(v) is int for v in bounds)
        else:
            # Fehlende Float-Grenzen unverändert erhalten, keine Ersatzwerte ableiten.
            valid = all(v is None or (type(v) in (int, float) and isfinite(v))
                        for v in bounds)
        if not valid or (all(v is not None for v in bounds) and bounds[0] > bounds[1]):
            raise ValueError('Ungültige XYZ-Typgrenzen')
        if kind == 'ScaledInteger':
            if (any(type(attribute[k]) not in (int, float) or not isfinite(attribute[k])
                    for k in ('scale', 'offset')) or attribute['scale'] == 0):
                raise ValueError('Ungültige XYZ-Skalierung')
    return deepcopy(attributes)


def run_probe(path, read_cells):
    """Prüft die ganze Übergabe vor dem ersten Leseraufruf; schreibt keine Datei.

    read_cells erhält eine Berichtskopie und liefert angeforderte gelesene Zellen.
    Alternativ liefert der Leser ein Objekt mit cells und xyz_attribute_types.
    Typmetadaten werden strukturell geprüft; ihre E57-Herkunft bleibt Leseraufgabe.
    Die Herkunfts-Hashes beziehen sich ausschließlich auf die Stichprobeneingabe.
    """
    payload = load_probe_input(path)
    results = []
    for entry in payload['reports']:
        report = entry['report']
        cells = read_cells(deepcopy(report))
        attributes = None
        if isinstance(cells, dict):
            if set(cells) != {'cells', 'xyz_attribute_types'}:
                raise ValueError('Unvollständige strukturierte Leserantwort')
            attributes = copy_attribute_types(cells['xyz_attribute_types'])
            cells = cells['cells']
        result = merge_probe_results(report, cells)
        result['xyz_attribute_types'] = attributes
        results.append({'setup': entry['setup'], 'input_sha256': entry['input_sha256'],
                        'source': report['source'], 'reference': report['reference'],
                        'result': result})
    return {'geometry_verified': False, 'reports': results}


def merge_probe_results(report, cells):
    """Ordnet gelesene Zellen zu; der Aufrufer muss die Übergabe zuvor prüfen.

    cells enthält nur tatsächlich gelesene angeforderte Zellen mit e57_row,
    e57_column, status und reference_xyz_m. Nicht gelesene Zellen sind missing.
    Keine Pose, Rundung oder Koordinatenkorrektur wird angewendet.
    """
    validate_report(report, expected_count=len(report['samples']))
    requested = {(s['e57_row'], s['e57_column']) for s in report['samples']}
    observed = {}
    for cell in cells:
        key = (cell['e57_row'], cell['e57_column'])
        if any(type(v) is not int or v < 0 for v in key):
            raise ValueError('Ungültiger E57-Rasterindex')
        if key not in requested or key in observed:
            raise ValueError('Unbekannte oder doppelte E57-Probezelle')
        status = cell['status']
        point = cell['reference_xyz_m']
        if status == 'valid':
            if (not isinstance(point, list) or len(point) != XYZ_DIMENSIONS
                    or any(type(v) not in (int, float) or not isfinite(v) for v in point)
                    or not any(v != 0 for v in point)):
                raise ValueError('Ungültige E57-Koordinaten')
        elif status != 'invalid' or point is not None:
            raise ValueError('Ungültiger Status einer gelesenen E57-Zelle')
        observed[key] = (status, point)
    results = []
    for sample in report['samples']:
        status, point = observed.get((sample['e57_row'], sample['e57_column']),
                                     ('missing', None))
        if status != sample['status']:
            raise ValueError('E57-Stichprobenstatus hat sich geändert')
        results.append({'sample': deepcopy(sample), 'reference_status': status,
                        'reference_xyz_m': deepcopy(point)})
    return {'geometry_verified': False, 'samples': results}
