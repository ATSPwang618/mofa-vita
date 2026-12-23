#!/usr/bin/env python3
"""Build a Japanese-only UI archive from the existing Switch PNG export."""

import argparse
from collections import defaultdict
from hashlib import sha256
from io import BytesIO
import json
from pathlib import Path
import struct

from PIL import Image

ALTERED_ATLAS_BOUNDS = (960, 1080)


def pack(source, output):
    manifest = json.loads((source / "manifest.json").read_bytes())
    atlases = defaultdict(list)
    for image in manifest["images"]:
        if image.get("archive") == "allui" and image["name"].upper().endswith("_JA.NXZ"):
            atlases[image["name"]].append(image)
    if not {"CONF_PARTS_JA.NXZ", "MENU_PARTS_JA.NXZ", "DISP_PARTS_JA.NXZ"} <= set(atlases):
        raise ValueError("Japanese UI images are missing from the export")

    def image_data(image):
        raw = (source / image["path"]).read_bytes()
        if sha256(raw).hexdigest() != image["sha256"] or not raw.startswith(b"\x89PNG\r\n\x1a\n"):
            raise ValueError(f"Invalid exported image: {image['path']}")
        size = struct.unpack_from(">2I", raw, 16)
        if list(size) != image["size"]:
            raise ValueError(f"Unexpected image dimensions: {image['path']}")
        if any(dimension > limit for dimension, limit in zip(size, ALTERED_ATLAS_BOUNDS)):
            # Keep the UV/layout dimensions and fit the encoded PNG to the
            # Vita deferred Alter path. The source export preserves thin
            # strips such as conf_line at full width.
            factor = min(limit / dimension for dimension, limit in zip(size, ALTERED_ATLAS_BOUNDS))
            size = tuple(max(1, round(dimension * factor)) for dimension in size)
            with Image.open(BytesIO(raw)) as png:
                resized = png.resize(size, Image.Resampling.LANCZOS)
                with BytesIO() as buffer:
                    resized.save(buffer, format="PNG")
                    raw = buffer.getvalue()
        return struct.pack("<4s7I", b"KIMG", 1, *image["logical_full"], *size, 7, len(raw)) + raw

    def atlas_data(rows):
        rows.sort(key=lambda row: row["texture"])
        if [row["texture"] for row in rows] != list(range(len(rows))):
            raise ValueError("Japanese UI atlas indices are not complete")
        data = bytearray(struct.pack("<4s2I", b"KATL", 1, len(rows)))
        for image in rows:
            name = image["texture_name"].encode("utf-8")
            raw = image_data(image)
            data.extend(struct.pack("<2I", len(name), len(raw)) + name + raw)
        return data

    members = [(name, atlas_data(rows)) for name, rows in sorted(atlases.items())]
    metadata = {row["path"]: row["sha256"] for row in manifest["non_images"]}
    for name, relative in (
        ("SYSMES_TEXT.DAT", "metadata/allui/00067_SYSMES_TEXT.DAT.bin"),
        ("CONTHELP_TXT_UV.BIN", "metadata/allui/00068_CONTHELP_TXT_UV.BIN.bin"),
    ):
        raw = (source / relative).read_bytes()
        if sha256(raw).hexdigest() != metadata[relative]:
            raise ValueError(f"Invalid exported UI data: {relative}")
        members.append((name, raw))

    output.mkdir()
    with (output / "allui_ja.mrg").open("xb") as mrg, (output / "allui_ja.hed").open("xb") as hed, (output / "allui_ja.nam").open("xb") as nam:
        for name, data in members:
            sectors = (len(data) + 2047) // 2048
            hed.write(struct.pack("<I2H", mrg.tell() // 2048, sectors, sectors))
            nam.write(struct.pack("<30s2s", name.encode("ascii"), b"\r\n"))
            mrg.write(data)
            mrg.write(bytes(sectors * 2048 - len(data)))
        hed.write(b"\xff" * 8)
    print(f"{output}: {len(atlases)} atlases, {sum(map(len, atlases.values()))} images and Japanese UI text")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="existing Switch PNG export with its manifest.json")
    parser.add_argument("output", type=Path, help="new directory for allui_ja.hed/nam/mrg")
    args = parser.parse_args()
    pack(args.source, args.output)
