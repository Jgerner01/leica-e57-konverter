"""Zweck: Gespeicherte JPEG-XR-Mantissenbreite und reine Rundungshypothese prüfen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
"""
import argparse
import json
import math
import struct
from collections import Counter
from pathlib import Path
from probe_block2_families import Bits

ROOT = Path(__file__).resolve().parent.parent
SCV6_HEADER_BYTES = 28
MAX_IFD_ENTRIES = 128
CODESTREAM_PREFIX_BYTES = 256
FLOAT_MANTISSA_BITS = 23
IMAGE_OFFSET_TAG = 0xBCC0


def parse_header(data):
    if data[:8] != b"WMPHOTO\x00":
        raise ValueError("JPEG-XR-Codestreamsignatur fehlt")
    bits = Bits(data[8:], "msb")
    version, subversion = bits.integer(4), bits.integer(4)
    if version != 1 or subversion not in (0, 1, 9):
        raise ValueError("Nicht untersuchte Codestreamversion")
    tiling, frequency = bits.bit(), bits.bit()
    orientation, index_table, overlap = bits.integer(3), bits.bit(), bits.integer(2)
    short, long_word, window, trim, stretch, swapped, reserved, alpha = [bits.bit() for _ in range(8)]
    color, depth = bits.integer(4), bits.integer(4)
    if tiling or window or stretch or alpha or color != 0 or depth != 7 or overlap == 3:
        raise ValueError("Präzisionsprobe unterstützt nur ungekacheltes einkanaliges Float32 ohne Fenster/Alpha")
    size_bits = 16 if short else 32
    columns, rows = bits.integer(size_bits) + 1, bits.integer(size_bits) + 1
    bits.skip((-bits.position) % 8)
    plane_color, scaled, subband = bits.integer(3), bits.bit(), bits.integer(4)
    if plane_color != 0 or subband != 0:
        raise ValueError("Nur einkanaliger vollständiger Subband-Satz untersucht")
    mantissa, bias = bits.integer(8), bits.integer(8)
    if not 1 <= mantissa <= FLOAT_MANTISSA_BITS:
        raise ValueError("Mantissenbreite außerhalb des untersuchten Bereichs")
    if not bits.bit():
        raise ValueError("DC-Quantisierung nicht im Frame festgelegt")
    quantizers = [bits.integer(8)]
    for _ in range(2):
        if bits.bit():
            quantizers.append(quantizers[-1])
        else:
            if not bits.bit():
                raise ValueError("Quantisierung nicht im Frame festgelegt")
            quantizers.append(bits.integer(8))
    return {"columns": columns, "rows": rows, "mantissa_bits": mantissa,
            "exponent_bias": bias if bias < 128 else bias - 256,
            "quantizer_indices_dc_lp_hp": quantizers, "scaled": bool(scaled),
            "frequency_mode": bool(frequency), "trim_flexbits": bool(trim),
            "overlap": overlap, "orientation": orientation, "index_table": bool(index_table),
            "long_word": bool(long_word), "rb_swapped": bool(swapped), "reserved": reserved}


def inspect(path):
    with path.open("rb") as stream:
        header = stream.read(SCV6_HEADER_BYTES)
        if len(header) != SCV6_HEADER_BYTES or header[:4] != b"SCV6":
            raise ValueError("SCV6-Header fehlt")
        rows, length, columns = struct.unpack_from("<III", header, 8)
        prefix = stream.read(8)
        if prefix[:4] != b"II\xbc\x01":
            raise ValueError("Unbekannter JPEG-XR-Container")
        ifd_offset = struct.unpack_from("<I", prefix, 4)[0]
        if ifd_offset + 2 > length:
            raise ValueError("IFD außerhalb des Distanzblocks")
        stream.seek(SCV6_HEADER_BYTES + ifd_offset)
        count_bytes = stream.read(2)
        if len(count_bytes) != 2:
            raise ValueError("IFD abgeschnitten")
        count = struct.unpack("<H", count_bytes)[0]
        if count > MAX_IFD_ENTRIES or ifd_offset + 2 + count * 12 > length:
            raise ValueError("IFD-Größenlimit verletzt")
        image_offsets = []
        for _ in range(count):
            entry = stream.read(12)
            if len(entry) != 12:
                raise ValueError("IFD-Eintrag abgeschnitten")
            tag, kind, items, value = struct.unpack("<HHII", entry)
            if tag == IMAGE_OFFSET_TAG:
                if kind != 4 or items != 1:
                    raise ValueError("Unbekannter Typ des Codestreamoffsets")
                image_offsets.append(value)
        if len(image_offsets) != 1 or not 0 <= image_offsets[0] < length:
            raise ValueError("Codestreamoffset fehlt oder ist ungültig")
        stream.seek(SCV6_HEADER_BYTES + image_offsets[0])
        result = parse_header(stream.read(min(CODESTREAM_PREFIX_BYTES, length - image_offsets[0])))
        if (result["rows"], result["columns"]) != (rows, columns):
            raise ValueError("Rastergrößen widersprechen sich")
        return result


def rounding_bracket(value, mantissa):
    if not math.isfinite(value) or value <= 0 or not 1 <= mantissa <= FLOAT_MANTISSA_BITS:
        raise ValueError("Positive endliche Distanz und gültige Mantisse erforderlich")
    exponent = math.frexp(value)[1] - 1
    step = math.ldexp(1.0, exponent - mantissa)
    return math.floor(value / step) * step, math.ceil(value / step) * step, step


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("roots", nargs="+", type=Path)
    parser.add_argument("--neighborhoods", nargs="*", type=Path, default=[])
    parser.add_argument("--output", type=Path, default=ROOT / "docs/range-precision.json")
    args = parser.parse_args()
    files = sorted({p.resolve() for root in args.roots for p in root.rglob("*.scan")})
    if not files:
        parser.error("Keine Scan-Dateien gefunden")
    headers = {str(path): inspect(path) for path in files}
    cases = []
    for report_path in args.neighborhoods:
        report = json.loads(report_path.read_text(encoding="utf-8-sig"))
        for point in report["neighborhoods"]:
            path = str((Path(report["source"]) / point["source_slice"]).resolve())
            precision = headers[path]["mantissa_bits"]
            raw, reference = point["center_range_m"], point["reference_range_m"]
            lower, upper, step = rounding_bracket(reference, precision)
            bits = struct.unpack("<I", struct.pack("<f", raw))[0]
            cases.append({"file": path, "raw_global_row": point["original_error"]["raw_global_row"],
                          "raw_column": point["original_error"]["raw_column"], "mantissa_bits": precision,
                          "raw_range_m": raw, "reference_range_m": reference,
                          "reference_grid_step_m": step, "lower_representable_m": lower, "upper_representable_m": upper,
                          "raw_in_rounding_bracket": raw in (lower, upper),
                          "absolute_error_in_grid_steps": abs(raw - reference) / step,
                          "unused_float_mantissa_bits_zero": bits & ((1 << (FLOAT_MANTISSA_BITS - precision)) - 1) == 0})
    counts = Counter(h["mantissa_bits"] for h in headers.values())
    output = {"method": "Beschränkte Headerprobe für beobachtetes ungekacheltes Float32-Profil. Rundungshypothese: Rohdistanz ist unterer oder oberer darstellbarer Wert um die E57-Referenzdistanz. Keine Aussage über Gesamtfehler verlustbehafteter Transformationskompression; keine Korrektur.",
              "files_checked": len(headers), "mantissa_bit_counts": dict(counts), "headers": headers,
              "extreme_cases": cases, "extremes_inside_rounding_bracket": sum(p["raw_in_rounding_bracket"] for p in cases)}
    args.output.write_text(json.dumps(output, ensure_ascii=False, indent=2), encoding="utf-8")
    print(json.dumps({"files": len(headers), "mantissa_bits": dict(counts), "extremes": len(cases),
                      "inside_bracket": output["extremes_inside_rounding_bracket"],
                      "quantizer_indices": sorted({tuple(h["quantizer_indices_dc_lp_hp"]) for h in headers.values()})}))


if __name__ == "__main__":
    main()
