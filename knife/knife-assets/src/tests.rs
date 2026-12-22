use super::*;
use std::process::Command;

#[test]
fn python_interop_and_strict_mount() {
    let root = std::env::temp_dir().join(format!("knife-pak-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let packed = root.join("packed");
    let script = r#"
from pathlib import Path
import sys, hashlib
from vita_asset_pipeline import pak
src=Path(sys.argv[1])/'src'
(src/'zc').mkdir(parents=True)
items={}
for name,data in [('vita-540p-assets.json',b'{}'),('zc/a.otf',b'font'),('a.mrg',b'0123456789'),('movie.mp4',b'media')]:
    (src/name).write_bytes(data)
    items[name]=dict(bytes=len(data),sha256=hashlib.sha256(data).hexdigest())
pak.pack(src,src.parent/'packed',items)
"#;
    assert!(
        Command::new(if cfg!(windows) { "python" } else { "python3" })
            .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
            .args(["-B", "-c", script])
            .arg(&root)
            .status()
            .unwrap()
            .success()
    );
    assert!(!mount(&root.join("src")).unwrap());
    assert_eq!(read(root.join("src/a.mrg")).unwrap(), b"0123456789");
    let part = packed.join("data00.pak");
    let original = fs::read(&part).unwrap();
    fs::remove_file(&part).unwrap();
    assert!(mount(&packed).is_err());
    for i in [0, 8, 24, 32, 64, 161] {
        let mut bad = original.clone();
        bad[i] ^= 1;
        fs::write(&part, bad).unwrap();
        assert!(mount(&packed).is_err());
    }
    fs::write(&part, &original[..original.len() - 1]).unwrap();
    assert!(mount(&packed).is_err());
    fs::write(&part, original).unwrap();
    assert!(mount(&packed).unwrap());
    fs::write(packed.join("stale"), b"old").unwrap();
    assert!(!exists(packed.join("stale")));
    assert_eq!(
        files(&packed.join("zc")).unwrap(),
        [packed.join("zc/a.otf")]
    );
    assert_eq!(read(packed.join("zc/a.otf")).unwrap(), b"font");
    let mut file = AssetFile::open(packed.join("a.mrg")).unwrap();
    assert_eq!(file.seek(SeekFrom::End(-2)).unwrap(), 8);
    let mut buf = [0; 4];
    assert_eq!(file.read(&mut buf).unwrap(), 2);
    assert_eq!(&buf[..2], b"89");
    assert_eq!(file.read(&mut buf).unwrap(), 0);
    assert!(file.seek(SeekFrom::Start(11)).is_err());
    assert!(file.seek(SeekFrom::Current(-11)).is_err());
    assert_eq!(file.seek(SeekFrom::Start(0)).unwrap(), 0);
    file.read_exact(&mut buf).unwrap();
    assert_eq!(&buf, b"0123");
    drop(file);
    fs::remove_dir_all(root).unwrap();
}
