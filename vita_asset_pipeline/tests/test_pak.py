import hashlib
import tempfile
import unittest
from pathlib import Path
from vita_asset_pipeline import pak


class PackTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        self.src, self.out = root / 'assets', root / 'packs'
        (self.src / 'movie').mkdir(parents=True)
        self.items = {}
        for name, data in [('vita-540p-assets.json', b'{}'), ('movie/logo.mp4', b'ab' * 65536),
                           ('voice.mrg', b'voice' * 3000), ('bgm.mrg', b'bgm'), ('zc/font.otf', b'font')]:
            path = self.src / name
            path.parent.mkdir(exist_ok=True)
            path.write_bytes(data)
            self.items[name] = dict(bytes=len(data), sha256=hashlib.sha256(data).hexdigest())

    def test_roundtrip(self):
        pak.pack(self.src, self.out, self.items)
        self.assertEqual(sorted(f.name for f in self.out.iterdir()), list(pak.NAMES))
        pak.verify(self.out, self.items)
        other = self.out.with_name('other')
        pak.pack(self.src, other, dict(reversed(list(self.items.items()))))
        for name in pak.NAMES:
            self.assertEqual((self.out / name).read_bytes(), (other / name).read_bytes())
        with self.assertRaises(FileExistsError):
            pak.pack(self.src, self.out, self.items)

    def test_corruption(self):
        pak.pack(self.src, self.out, self.items)
        p = self.out / pak.NAMES[1]
        original = p.read_bytes()
        for i in (0, 69, -1):
            data = bytearray(original)
            data[i] ^= 1
            p.write_bytes(data)
            with self.assertRaises(ValueError):
                pak.verify(self.out, self.items)
        p.unlink()
        with self.assertRaises(OSError):
            pak.verify(self.out, self.items)

    def test_bad_source_and_limits(self):
        with self.assertRaises(ValueError):
            pak.pack(self.src, self.src / 'nested', self.items)
        with self.assertRaises(ValueError):
            pak.layout({**self.items, '../unsafe': self.items['bgm.mrg']})
        with self.assertRaises(ValueError):
            pak.layout({**self.items, 'too_big': dict(bytes=2**31, sha256='00'*32)})
        (self.src / 'voice.mrg').write_bytes(b'x' * 15000)
        with self.assertRaises(ValueError):
            pak.pack(self.src, self.out, self.items)
        self.assertFalse(self.out.exists())
