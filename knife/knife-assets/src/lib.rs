//! Read-only MOFAPAK1 filesystem. The game mounts a single immutable asset root
//! before starting workers. Outside that root all paths remain native files.
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::OnceLock,
};

const PARTS: [&str; 3] = ["data00.pak", "data01.pak", "data02.pak"];
const HEADER: usize = 64;
const RECORD: usize = 140;
const ALIGN: u64 = 4096;
const MARKER: &str = "vita-540p-assets.json";
static MOUNT: OnceLock<Mount> = OnceLock::new();

struct Mount {
    manifest: [u8; 32],
    root: PathBuf,
    files: BTreeMap<PathBuf, Extent>,
}

/// Exposed for native decoders with their own file callbacks.
pub struct Extent {
    pub path: PathBuf,
    pub offset: u32,
    pub size: u32,
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid or mixed MOFAPAK1 set")
}
fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

impl Mount {
    fn load(root: &Path) -> io::Result<Option<Self>> {
        let mut present = 0;
        for part in PARTS {
            if root.join(part).try_exists()? {
                present += 1;
            }
        }
        if present == 0 {
            return Ok(None);
        }
        if present != PARTS.len() {
            return Err(invalid());
        }
        let mut index = Vec::new();
        let mut manifest = [0; 32];
        let mut lengths = [0; 3];
        for (part, name) in PARTS.iter().enumerate() {
            let mut file = File::open(root.join(name))?;
            let mut h = [0; HEADER];
            file.read_exact(&mut h)?;
            let count = word(&h, 16) as usize;
            let len = file.metadata()?.len();
            if &h[..8] != b"MOFAPAK1"
                || word(&h, 8) != part as u32
                || word(&h, 12) != 3
                || !(3..=512).contains(&count)
                || word(&h, 20) != RECORD as u32
                || len > i32::MAX as u64
                || u64::from(word(&h, 28)) != len
            {
                return Err(invalid());
            }
            lengths[part] = len;
            let mut table = vec![0; count * RECORD];
            file.read_exact(&mut table)?;
            if crc32fast::hash(&table) != word(&h, 24) {
                return Err(invalid());
            }
            if part == 0 {
                index = table;
                manifest.copy_from_slice(&h[32..]);
            } else if index != table || manifest != h[32..] {
                return Err(invalid());
            }
        }
        let mut files = BTreeMap::new();
        let mut ends = [(HEADER + index.len()) as u64; 3];
        for row in index.chunks_exact(RECORD) {
            let n = row[..96].iter().position(|&b| b == 0).ok_or_else(invalid)?;
            let name = std::str::from_utf8(&row[..n]).map_err(|_| invalid())?;
            if row[n..96].iter().any(|&b| b != 0)
                || name.split('/').any(|s| {
                    matches!(s, "" | "." | "..")
                        || !s
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                })
                || (name == MARKER && row[108..] != manifest)
            {
                return Err(invalid());
            }
            let part = word(row, 96) as usize;
            let offset = word(row, 100);
            let size = word(row, 104);
            if part >= 3 || size == 0 || u64::from(offset) != ends[part].next_multiple_of(ALIGN) {
                return Err(invalid());
            }
            ends[part] = u64::from(offset) + u64::from(size);
            let extent = Extent {
                path: root.join(PARTS[part]),
                offset,
                size,
            };
            if ends[part] > lengths[part] || files.insert(PathBuf::from(name), extent).is_some() {
                return Err(invalid());
            }
        }
        if lengths != ends || !files.contains_key(Path::new(MARKER)) {
            return Err(invalid());
        }
        Ok(Some(Self {
            manifest,
            root: root.to_owned(),
            files,
        }))
    }
}

/// Only an entirely absent set selects loose mode. Never patch holes with loose files.
pub fn mount(root: &Path) -> io::Result<bool> {
    if let Some(existing) = MOUNT.get() {
        return if existing.root == root {
            Ok(true)
        } else {
            Err(invalid())
        };
    }
    let Some(set) = Mount::load(root)? else {
        return Ok(false);
    };
    MOUNT.set(set).map_err(|_| invalid())?;
    Ok(true)
}

pub fn manifest_sha256() -> Option<String> {
    MOUNT
        .get()
        .map(|m| m.manifest.iter().map(|b| format!("{b:02x}")).collect())
}

pub fn extent(path: &Path) -> io::Result<Option<&'static Extent>> {
    if let Some(m) = MOUNT.get()
        && let Ok(name) = path.strip_prefix(&m.root)
    {
        return m
            .files
            .get(name)
            .map(Some)
            .ok_or_else(|| io::ErrorKind::NotFound.into());
    }
    Ok(None)
}

pub fn exists(path: impl AsRef<Path>) -> bool {
    let path = path.as_ref();
    match extent(path) {
        Ok(Some(_)) => true,
        Ok(None) => path.is_file(),
        Err(_) => false,
    }
}

pub fn files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    if let Some(m) = MOUNT.get()
        && let Ok(relative) = dir.strip_prefix(&m.root)
    {
        return Ok(m
            .files
            .keys()
            .filter(|p| p.parent() == Some(relative))
            .map(|p| m.root.join(p))
            .collect());
    }
    Ok(fs::read_dir(dir)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect())
}

/// Each open owns a distinct OS handle: seeks never move another decoder's cursor.
pub struct AssetFile {
    file: File,
    base: u64,
    len: u64,
    pos: u64,
}
impl AssetFile {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        let (file, base, len) = if let Some(e) = extent(path)? {
            let mut f = File::open(&e.path)?;
            f.seek(SeekFrom::Start(e.offset.into()))?;
            (f, u64::from(e.offset), u64::from(e.size))
        } else {
            let f = File::open(path)?;
            let meta = f.metadata()?;
            if !meta.is_file() {
                return Err(invalid());
            }
            (f, 0, meta.len())
        };
        Ok(Self {
            file,
            base,
            len,
            pos: 0,
        })
    }
    pub fn size(&self) -> u64 {
        self.len
    }
    /// Desktop memory maps must never expose adjacent PAK members.
    pub fn loose_file(&self) -> Option<&File> {
        (self.base == 0).then_some(&self.file)
    }
}
impl Read for AssetFile {
    fn read(&mut self, dst: &mut [u8]) -> io::Result<usize> {
        let limit = (self.len - self.pos).min(dst.len() as u64) as usize;
        if limit == 0 {
            return Ok(0);
        }
        let count = self.file.read(&mut dst[..limit])?;
        self.pos += count as u64;
        Ok(count)
    }
}
impl Seek for AssetFile {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let next = match from {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::Current(n) => self.pos.checked_add_signed(n),
            SeekFrom::End(n) => self.len.checked_add_signed(n),
        }
        .filter(|&p| p <= self.len)
        .ok_or(io::ErrorKind::InvalidInput)?;
        self.file.seek(SeekFrom::Start(self.base + next))?;
        self.pos = next;
        Ok(next)
    }
}

pub fn read(path: impl AsRef<Path>) -> io::Result<Vec<u8>> {
    let path = path.as_ref();
    let Some(e) = extent(path)? else {
        return fs::read(path);
    };
    // Large archives, movies and banks must use AssetFile instead.
    if e.size > 32 * 1024 * 1024 {
        return Err(invalid());
    }
    let mut data = vec![0; e.size as usize];
    AssetFile::open(path)?.read_exact(&mut data)?;
    Ok(data)
}
pub fn read_to_string(path: impl AsRef<Path>) -> io::Result<String> {
    String::from_utf8(read(path)?).map_err(|_| invalid())
}

#[cfg(test)]
mod tests;
