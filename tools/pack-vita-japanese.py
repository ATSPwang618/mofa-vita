#!/usr/bin/env python3
"""Pack Japanese story text and font alongside an existing Vita PAK set."""

import argparse
from hashlib import sha256
from pathlib import Path
import struct
import sys
from zlib import crc32

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from vita_asset_pipeline.pak import ENTRY, HEADER, MARKER, NAMES


def read_base(directory):
    table = None
    binding = None
    for part, name in enumerate(NAMES):
        path = directory / name
        with path.open("rb") as file:
            magic, index, parts, count, stride, crc, length, marker = HEADER.unpack(file.read(HEADER.size))
            if (magic, index, parts, stride, length) != (b"MOFAPAK1", part, 3, ENTRY.size, path.stat().st_size) or not 3 <= count <= 512:
                raise ValueError(f"Invalid PAK header: {name}")
            index_bytes = file.read(count * stride)
            if len(index_bytes) != count * stride or crc32(index_bytes) != crc:
                raise ValueError(f"Invalid PAK directory: {name}")
            if table is not None and (table != index_bytes or marker != binding):
                raise ValueError("Mixed PAK volumes")
            table, binding = index_bytes, marker
    entries = {name.rstrip(b"\0").decode("ascii"): fields
               for name, *fields in ENTRY.iter_unpack(table)}

    def member(name):
        part, offset, length, digest = entries[name]
        with (directory / NAMES[part]).open("rb") as file:
            file.seek(offset)
            data = file.read(length)
        if len(data) != length or sha256(data).digest() != digest:
            raise ValueError(f"Invalid PAK member: {name}")
        return data

    if sha256(member(MARKER)).digest() != binding:
        raise ValueError("PAK is bound to a different manifest")
    return binding.hex(), unpack_mrg(member("script_text.mrg"))


def unpack_mrg(data):
    if len(data) < 8 or data[:6] != b"mrgd00":
        raise ValueError("Expected an mrgd00 script archive")
    count = struct.unpack_from("<H", data, 6)[0]
    base = 8 + 8 * count
    if count == 0 or base > len(data):
        raise ValueError("Invalid script archive directory")
    blocks = []
    for sector, offset, high, low in struct.iter_unpack("<4H", data[8:base]):
        start = base + (sector << 11) + (offset & 0xFFF) + ((offset >> 12) << 27)
        length = low + ((high - 1) // 32 * 0x10000 if high else 0)
        if sector == 0xFFFF or start + length > len(data):
            raise ValueError("Invalid script archive entry")
        blocks.append(data[start:start + length])
    return blocks


def read_lines(offsets, data):
    starts = [start for start, in struct.iter_unpack(">I", offsets)]
    ends = starts[1:] + [len(data)]
    return [data[a:min(b, len(data))] for a, b in zip(starts, ends)]


def pack(source, base, output):
    binding, previous = read_base(base)
    original = unpack_mrg((source / "script_text.mrg").read_bytes())
    if len(previous) != 4 or len(original) != 10:
        raise ValueError("Expected the compact English/Chengkong and original multilingual script layouts")
    ja_offsets, ja_text, en_offsets, en_text = original[:4]
    if len(ja_offsets) != len(en_offsets) or not previous[0].startswith(en_offsets):
        raise ValueError("Source script row IDs differ from the compact PAK")
    old_en, new_en = read_lines(*previous[:2]), read_lines(en_offsets, en_text)
    changed = [i for i, (old, new) in enumerate(zip(old_en, new_en)) if old != new]
    # The known source revision has one amended English line at the same ID.
    if changed not in ([], [964]):
        raise ValueError(f"Unexpected English row changes: {changed[:12]}")
    if not any("\u3041" <= ch <= "\u30fa" for ch in ja_text.decode("utf-8")):
        raise ValueError("The first script pair has no Japanese kana")
    font = (source / "ja" / "FOT-MatissePro-B.otf").read_bytes()
    if not font.startswith(b"OTTO") or not 4 <= len(font) <= 16 * 1024 * 1024:
        raise ValueError("Invalid Japanese OpenType font")
    with output.open("xb") as file:
        file.write(struct.pack("<8s64s3I", b"KNIFEJA1", binding.encode("ascii"),
                               len(ja_offsets), len(ja_text), len(font)))
        for block in (ja_offsets, ja_text, font):
            file.write(block)
    print(f"{output}: {len(ja_offsets)//4} Japanese rows, {len(font)} font bytes, base {binding}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="directory with readable script_text.mrg and ja font")
    parser.add_argument("base_paks", type=Path, help="current EN/ZC assets directory")
    parser.add_argument("output", type=Path, help="new language-ja.mrg for the WitchontheHolyNight data root")
    args = parser.parse_args()
    pack(args.source, args.base_paks, args.output)
