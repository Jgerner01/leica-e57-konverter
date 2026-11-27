"""Zweck: Block-2-Codierungshypothesen reproduzierbar widerlegen oder eingrenzen.
Hardware: Leica RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
"""

import argparse
import json
import struct
import subprocess
from pathlib import Path

BITS_PER_BYTE = 8
NIBBLES_PER_BYTE = 2
NIBBLE_BITS = 4
NIBBLE_MASK = 15
BLOCK_INDEX = 2
NIBBLE_BLOCK_INDEX = 4
MAX_BLOCK_BYTES = 128 * 1024 * 1024
DEFAULT_ROWS = 10
FIXED_WIDTHS = range(5)
PROJECT_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_CLI = Path("C:/rust-target/leica-e57-konverter/debug/rtc360-cli.exe")


def bit_at(data, position, order):
    shift = position % BITS_PER_BYTE
    if order == "msb":
        shift = BITS_PER_BYTE - 1 - shift
    return (data[position // BITS_PER_BYTE] >> shift) & 1


def probe_rice(data, widths, order, stop):
    """Prüft Grenzen, ohne unbestätigte Codes als Messwerte zurückzugeben."""
    position = 0
    decoded = 0
    total_bits = len(data) * BITS_PER_BYTE
    for width in widths:
        while position < total_bits and bit_at(data, position, order) != stop:
            position += 1
        if position == total_bits:
            return {"complete": False, "samples": decoded, "remaining_bits": 0,
                    "reason": "unary_terminator_missing", "length_compatible": False}
        position += 1
        if width > total_bits - position:
            return {"complete": False, "samples": decoded,
                    "remaining_bits": total_bits - position,
                    "reason": "remainder_truncated", "length_compatible": False}
        position += width
        decoded += 1
    remaining = total_bits - position
    return {"complete": True, "samples": decoded, "remaining_bits": remaining,
            "reason": None, "length_compatible": remaining < BITS_PER_BYTE}


def read_block(stream, block):
    length = block["bytes"]
    if not 0 <= length <= MAX_BLOCK_BYTES:
        raise ValueError("Block überschreitet Größenlimit")
    stream.seek(block["offset"])
    data = stream.read(length)
    if len(data) != length:
        raise ValueError("Datei während der Analyse abgeschnitten")
    return data


def analyze(path, cli, row_limit):
    result = subprocess.run([str(cli), "inspect-rows", str(path)],
                            capture_output=True, check=True)
    metadata = json.loads(result.stdout)
    reports = []
    with path.open("rb") as stream:
        for row in metadata["rows"][:row_limit]:
            columns = row["prefix"]["columns_candidate"]
            data = read_block(stream, row["blocks"][BLOCK_INDEX])
            nibbles = read_block(stream, row["blocks"][NIBBLE_BLOCK_INDEX])
            if len(nibbles) != (columns + 1) // NIBBLES_PER_BYTE:
                raise ValueError("Nibble-Block passt nicht zum Raster")
            candidates = []
            for order in ("msb", "lsb"):
                for stop in (0, 1):
                    for width in FIXED_WIDTHS:
                        candidates.append({"order": order, "stop": stop,
                            "width": str(width), **probe_rice(data, [width] * columns, order, stop)})
                    widths = [((nibbles[column // NIBBLES_PER_BYTE] >>
                               (NIBBLE_BITS if column % NIBBLES_PER_BYTE == 0 else 0))
                              & NIBBLE_MASK) >> 1 for column in range(columns)]
                    candidates.append({"order": order, "stop": stop,
                        "width": "nibble_high_first_shift1",
                        **probe_rice(data, widths, order, stop)})
            reports.append({"row": row["prefix"]["row_offset_candidate"],
                            "columns": columns, "block_bytes": len(data),
                            "candidates": candidates})
    return {"file": str(path), "rows_tested": len(reports),
            "note": "Nur Bitlängenprüfung. Auch ein passender Abschluss bestätigt weder Codec noch Messwerte.",
            "rows": reports}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("scan", type=Path)
    parser.add_argument("--cli", type=Path, default=DEFAULT_CLI)
    parser.add_argument("--rows", type=int, default=DEFAULT_ROWS)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    if args.rows <= 0:
        parser.error("--rows muss positiv sein")
    try:
        report = analyze(args.scan.resolve(), args.cli.resolve(), args.rows)
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Analyse fehlgeschlagen: {error}\n")
    output = json.dumps(report, ensure_ascii=False, indent=2)
    if args.output:
        args.output.write_text(output + "\n", encoding="utf-8")
    else:
        print(output)


if __name__ == "__main__":
    main()
