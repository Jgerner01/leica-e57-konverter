"""Zweck: Diagnosewinkel aller festen Stichproben aus gespeicherten Zeilenparametern.
Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner.
"""
import hashlib
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SETUPS = ('001', '005', '009')
ANGLE_TOLERANCE = 1e-10
FULL_CIRCLE_DEG = 360.0
EXPECTED_SAMPLES = 3360
RANGE_HASHES = (
    '3d8e11e65324d701ecc2275dcae4f2b466203e9b3e09c301ab69d9cc52696181',
    '595c5d37742779982608fd493cede94bb750ed1735217894ba9ddd818829ca61',
    '22c5ddd0b762fd7b2955946f02c115c7f5c650adb0d283aef7482edd8e95f0db',
)


def angles(parameters, column):
    azimuth = parameters[0] + column * parameters[2]
    mirror = parameters[1] + column * parameters[3]
    x = math.cos(mirror) * math.sin(azimuth)
    y = math.cos(mirror) * math.cos(azimuth)
    return {
        'raw_azimuth_rad': azimuth,
        'raw_mirror_angle_rad': mirror,
        'direction_azimuth_deg': math.degrees(math.atan2(y, x)) % FULL_CIRCLE_DEG,
        'direction_elevation_deg': math.degrees(math.asin(max(-1.0, min(1.0, math.sin(mirror))))),
    }


def complete(report, baseline):
    samples = report['samples']
    if len(samples) != EXPECTED_SAMPLES:
        raise ValueError('Unerwartete Stichprobenzahl')
    if any(report[key] != baseline[key] for key in ('source', 'reference')):
        raise ValueError('Quellen widersprüchlich')
    originals = [{k: v for k, v in s.items() if k != 'context'} for s in samples]
    if originals != baseline['samples']:
        raise ValueError('Ursprüngliche Stichproben verändert')
    identities = [(s['slice'], s['raw_row'], s['raw_column']) for s in samples]
    if len(set(identities)) != len(identities):
        raise ValueError('Doppelte Rasteridentität')
    rows = {}
    checked = 0
    maximum_residual = 0.0
    for sample in samples:
        if 'context' not in sample:
            continue
        context = sample['context']
        parameters = context['row_parameters']
        if len(parameters) != 4 or not all(math.isfinite(v) for v in parameters):
            raise ValueError('Ungültige Zeilenparameter')
        key = (sample['slice'], sample['raw_row'])
        if rows.setdefault(key, parameters) != parameters:
            raise ValueError('Widersprüchliche Parameter derselben Zeile')
        for field, value in angles(parameters, sample['raw_column']).items():
            stored = context[field]
            residual = abs(value - stored)
            if not math.isfinite(stored) or residual > ANGLE_TOLERANCE:
                raise ValueError('Vorhandener Winkel nicht reproduzierbar')
            maximum_residual = max(maximum_residual, residual)
        checked += 1
    output = []
    for sample in samples:
        key = (sample['slice'], sample['raw_row'])
        if key not in rows:
            raise ValueError('Zeilenparameter fehlen')
        output.append({**{k: sample[k] for k in ('slice', 'raw_row', 'raw_column')},
                       **angles(rows[key], sample['raw_column'])})
    return {'samples': output, 'verified_context_samples': checked,
            'row_count': len(rows), 'maximum_existing_angle_residual': maximum_residual}


def main():
    pending = []
    for setup, expected_hash in zip(SETUPS, RANGE_HASHES):
        context_path = ROOT / 'docs' / f'attribute-context-{setup}.json'
        range_path = ROOT / 'docs' / f'attribute-ranges-{setup}.json'
        context_data, range_data = context_path.read_bytes(), range_path.read_bytes()
        if hashlib.sha256(range_data).hexdigest() != expected_hash:
            raise ValueError('Vorab fixierter Distanzbericht verändert')
        report = json.loads(context_data)
        result = complete(report, json.loads(range_data))
        result.update(source=report['source'], reference=report['reference'],
                      context_sha256=hashlib.sha256(context_data).hexdigest(),
                      ranges_sha256=expected_hash, geometry_verified=False,
                      method='Alle festen Positionen; Winkel aus gespeicherten Parametern derselben Slice-/Rohzeile. Keine Neigungs-/Kinematikkorrektur; keine neue Rohdatenlesung.')
        destination = ROOT / 'docs' / f'attribute-angles-{setup}.json'
        if destination.exists():
            raise ValueError(f'Ausgabedatei existiert bereits: {destination}')
        pending.append((destination, result))
    for destination, result in pending:
        with destination.open('x', encoding='utf-8') as output:
            json.dump(result, output, ensure_ascii=False, indent=2, allow_nan=False)
            output.write('\n')
        print(destination.name, len(result['samples']), result['verified_context_samples'],
              result['row_count'], result['maximum_existing_angle_residual'])


if __name__ == '__main__':
    main()
