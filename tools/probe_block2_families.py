"""Zweck: Begrenzte Codierungsfamilien an Distanzextremen und Kontrollzeilen prüfen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
"""
import argparse
import hashlib
import itertools
import json
import subprocess
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CLI = Path("C:/rust-target/leica-e57-konverter/release/rtc360-cli.exe")
BITS_PER_BYTE = 8
MAX_PREFIX = 31
MAX_BLOCK_BYTES = 128 * 1024 * 1024
DEFAULT_POINTS = 3
GROUP_SIZES = (4, 8, 16, 32, 64, 128, 256)


class Bits:
    def __init__(self, data, order):
        self.data, self.order, self.position = data, order, 0

    def bit(self):
        if self.position >= len(self.data) * BITS_PER_BYTE:
            raise ValueError("Ende des Bitstroms")
        byte, shift = divmod(self.position, BITS_PER_BYTE)
        self.position += 1
        return (self.data[byte] >> (7 - shift if self.order == "msb" else shift)) & 1

    def integer(self, width):
        value = 0
        for index in range(width):
            bit = self.bit()
            value = (value << 1) | bit if self.order == "msb" else value | (bit << index)
        return value

    def skip(self, width):
        self.position += width
        if self.position > len(self.data) * BITS_PER_BYTE:
            raise ValueError("Unvollständiger Wert")

    def unary(self, stop):
        length = 0
        while self.bit() != stop:
            length += 1
            if length > MAX_PREFIX:
                raise ValueError("Präfix überschreitet untersuchte Wortbreite")
        return length

    def exact_end(self):
        remaining = len(self.data) * BITS_PER_BYTE - self.position
        return 0 <= remaining < BITS_PER_BYTE


def variable_code(data, widths, order, stop, family, remainder_first=False):
    bits = Bits(data, order)
    try:
        for width in widths:
            if remainder_first:
                bits.skip(width)
            prefix = bits.unary(stop)
            if family == "delta":
                # Elias-Delta: binäre Länge nach dem unären Längenpräfix.
                length = 1
                for _ in range(prefix):
                    length = (length << 1) | bits.bit()
                if length > MAX_PREFIX:
                    return False
                bits.skip(length - 1)
            else:
                tail = width if family == "rice" else prefix + width
                if not remainder_first:
                    bits.skip(tail)
        return bits.exact_end()
    except ValueError:
        return False


def grouped(data, count, order, group, header, align, padded):
    bits = Bits(data, order)
    try:
        for start in range(0, count, group):
            width = bits.integer(header)
            if width > MAX_PREFIX:
                return False
            bits.skip(width * (group if padded else min(group, count - start)))
            if align:
                bits.skip((-bits.position) % BITS_PER_BYTE)
        return bits.exact_end()
    except ValueError:
        return False


def packbits(data, count):
    position = decoded = 0
    while position < len(data):
        control = data[position]
        position += 1
        if control < 128:
            position += control + 1
            decoded += control + 1
        elif control > 128:
            position += 1
            decoded += 257 - control
        if position > len(data) or decoded > count:
            return False
    return decoded == count


def candidates(data, columns, mask, nibbles):
    outcomes = {}
    selections = {"all": list(range(columns)), "mask_set": [i for i in range(columns) if mask[i // 8] & (1 << (i % 8))]}
    for selection, indices in selections.items():
        count = len(indices)
        for order, stop in itertools.product(("msb", "lsb"), (0, 1)):
            for family in ("rice", "exp_golomb", "delta"):
                for width in range(9) if family != "delta" else (0,):
                    key = f"{selection}/{family}/{order}/stop{stop}/k{width}"
                    outcomes[key] = variable_code(data, [width] * count, order, stop, family)
            for low_first, mode, first in itertools.product((False, True), ("half", "ceil_half", "low3_half", "high_flag_zero"), (False, True)):
                raw = [value for byte in nibbles for value in ((byte & 15, byte >> 4) if low_first else (byte >> 4, byte & 15))][:columns]
                widths = [value // 2 if mode == "half" else (value + 1) // 2 if mode == "ceil_half" else (value & 7) // 2 if mode == "low3_half" else value // 2 if value < 8 else 0 for value in raw]
                key = f"{selection}/rice/{order}/stop{stop}/nibble_{'low' if low_first else 'high'}_{mode}/remainder_first{first}"
                outcomes[key] = variable_code(data, [widths[i] for i in indices], order, stop, "rice", first)
        for order, group, header, align, padded in itertools.product(("msb", "lsb"), GROUP_SIZES, (4, 5, 6, 8), (False, True), (False, True)):
            key = f"{selection}/groups/{order}/{group}/header{header}/align{align}/padded{padded}"
            outcomes[key] = grouped(data, count, order, group, header, align, padded)
        outcomes[f"{selection}/packbits"] = packbits(data, count)
    return outcomes


def read_block(stream, block):
    if not 0 <= block["bytes"] <= MAX_BLOCK_BYTES:
        raise ValueError("Blocklänge außerhalb des Limits")
    stream.seek(block["offset"])
    data = stream.read(block["bytes"])
    if len(data) != block["bytes"]:
        raise ValueError("Block abgeschnitten")
    return data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reports", type=Path, nargs="+", help="Berichte von inspect-range-outliers")
    parser.add_argument("--points", type=int, default=DEFAULT_POINTS)
    parser.add_argument("--output", type=Path, default=ROOT / "docs/block2-family-probe.json")
    args = parser.parse_args()
    if not 1 <= args.points <= 20:
        parser.error("--points muss zwischen 1 und 20 liegen")
    cache, selected = {}, {}
    for report_path in args.reports:
        report = json.loads(report_path.read_text(encoding="utf-8-sig"))
        for point in report["neighborhoods"][:args.points]:
            path = Path(report["source"]) / point["source_slice"]
            if path not in cache:
                cache[path] = json.loads(subprocess.check_output([str(CLI), "inspect-rows", str(path)]))
            rows = cache[path]["rows"]
            global_row = point["original_error"]["raw_global_row"]
            index = next(i for i, row in enumerate(rows) if row["prefix"]["row_offset_candidate"] == global_row)
            selected.setdefault((path, index), set()).add("range_extreme")
            neighbor = index + 1 if index + 1 < len(rows) else index - 1
            if neighbor >= 0:
                selected.setdefault((path, neighbor), set()).add("adjacent_control")
    results, passes = [], Counter()
    for (path, index), roles in selected.items():
        row = cache[path]["rows"][index]
        with path.open("rb") as stream:
            mask, data, nibbles = [read_block(stream, row["blocks"][i]) for i in (0, 2, 4)]
        columns = row["prefix"]["columns_candidate"]
        if len(mask) != (columns + 7) // 8 or len(nibbles) != (columns + 1) // 2:
            raise ValueError("Masken-/Nibblelänge widerspricht Raster")
        outcomes = candidates(data, columns, mask, nibbles)
        compatible = [name for name, valid in outcomes.items() if valid]
        passes.update(compatible)
        results.append({"file": str(path), "global_row": row["prefix"]["row_offset_candidate"], "roles": sorted(roles), "block_bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(), "candidates_tested": len(outcomes), "length_compatible": compatible})
        print(f"Zeile {len(results)}/{len(selected)}: {len(compatible)} von {len(outcomes)} längenkompatibel", flush=True)
    report = {"method": "Nur Strukturhypothesen, keine Messwertdecodierung. Maximal 31 Präfix-/Wertbits. MSB/LSB, vollständiges Raster und gesetzte Maskenbits. Abschluss ohne ganze Restbytes; beliebige bis zu 7 Paddingbits zugelassen. Kontrollzeile ist unmittelbar benachbart, kein unabhängiger Scan. Einzelne Längentreffer sind kein Codecnachweis.", "rows": results, "candidate_matches": dict(passes.most_common()), "compatible_with_all_rows": [name for name, count in passes.items() if count == len(results)]}
    args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
