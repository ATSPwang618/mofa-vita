"""Deterministic, uncompressed Vita asset volumes. Never modify the input tree."""
from hashlib import sha256
from pathlib import Path
import re
import struct
from tempfile import TemporaryDirectory
from zlib import crc32

NAMES = ('data00.pak', 'data01.pak', 'data02.pak')
MARKER = 'vita-540p-assets.json'
HEADER = struct.Struct('<8s6I32s')
ENTRY = struct.Struct('<96s3I32s')
ALIGN = 4096
LIMIT = 0x7fffffff  # signed 32-bit fseek on Vita


def align(n):
    return (n + ALIGN - 1) // ALIGN * ALIGN


def layout(inventory):
    """Largest first, with a stable tie-breaker and no split members."""
    if MARKER not in inventory or not 3 <= len(inventory) <= 512:
        raise ValueError('Invalid PAK file count or missing manifest')
    start = align(HEADER.size + ENTRY.size * len(inventory))
    ends = [start] * 3
    entries = []
    for name, row in sorted(inventory.items(), key=lambda item: (-item[1]['bytes'], item[0])):
        if not 0 < len(name) < 96 or any(
                not re.fullmatch(r'[A-Za-z0-9_.-]+', part) or part in ('.', '..')
                for part in name.split('/')):
            raise ValueError('Unsafe PAK name: ' + name)
        slot = min(range(3), key=ends.__getitem__)
        offset, size = align(ends[slot]), row['bytes']
        digest = bytes.fromhex(row['sha256'])
        if not 0 < size <= LIMIT - offset or len(digest) != 32:
            raise ValueError('Invalid PAK size, placement or digest: ' + name)
        entries.append((name, slot, offset, size, digest))
        ends[slot] = offset + size
    table = b''.join(ENTRY.pack(name.encode('ascii'), *fields) for name, *fields in entries)
    headers = [HEADER.pack(b'MOFAPAK1', i, 3, len(entries), ENTRY.size, crc32(table), ends[i],
                           bytes.fromhex(inventory[MARKER]['sha256'])) for i in range(3)]
    return entries, headers, table


def _transfer(source, size, output=None):
    digest = sha256()
    while size:
        chunk = source.read(min(size, 2**20))
        if not chunk:
            raise ValueError('Truncated input: ' + str(source.name))
        if output is not None:
            output.write(chunk)
        digest.update(chunk)
        size -= len(chunk)
    return digest.digest()


def verify(directory, inventory):
    """Reconstruct the expected index from the validated loose-file inventory."""
    entries, headers, table = layout(inventory)
    for slot, filename in enumerate(NAMES):
        with (directory / filename).open('rb') as src:
            if src.read(HEADER.size) != headers[slot] or src.read(len(table)) != table:
                raise ValueError('Mismatched PAK header or index: ' + filename)
            for name, part, offset, size, digest in entries:
                if slot == part:
                    padding = offset - src.tell()
                    if src.read(padding) != bytes(padding):
                        raise ValueError('Invalid PAK padding')
                    if _transfer(src, size) != digest:
                        raise ValueError('PAK SHA-256 mismatch: ' + name)
            if src.read(1):
                raise ValueError('Trailing PAK data: ' + filename)


def check_destination(assets: Path, directory: Path):
    assets, directory = assets.resolve(), directory.resolve()
    if directory.is_relative_to(assets):
        raise ValueError('PAK output must be outside source assets')
    if directory.exists():
        raise FileExistsError(f'PAK destination exists: {directory}')


def pack(assets: Path, directory: Path, inventory):
    check_destination(assets, directory)
    assets, directory = assets.resolve(), directory.resolve()
    entries, headers, table = layout(inventory)
    directory.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=directory.parent, prefix='.pak-') as temp:
        staging = Path(temp) / 'assets'
        staging.mkdir()
        for slot, filename in enumerate(NAMES):
            with (staging / filename).open('xb') as out:
                out.write(headers[slot])
                out.write(table)
                for name, part, offset, size, digest in entries:
                    if slot != part:
                        continue
                    out.write(bytes(offset - out.tell()))
                    with (assets / name).open('rb') as src:
                        if _transfer(src, size, out) != digest or src.read(1):
                            raise ValueError('Source changed while packing: ' + name)
            print(f'{filename}: {(staging / filename).stat().st_size} bytes', flush=True)
        verify(staging, inventory)
        staging.rename(directory)
