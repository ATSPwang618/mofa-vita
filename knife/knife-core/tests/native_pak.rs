use knife_core::format::archive::Archive;
use std::path::PathBuf;

#[test]
#[ignore = "requires matching KNIFE_PAK_ASSETS and KNIFE_LOOSE_ASSETS"]
fn archive_volumes_match_loose() {
    let root = PathBuf::from(std::env::var_os("KNIFE_PAK_ASSETS").unwrap());
    let loose = PathBuf::from(std::env::var_os("KNIFE_LOOSE_ASSETS").unwrap());
    assert!(knife_assets::mount(&root).unwrap());
    for (name, expected_volumes) in [
        ("jallpac", 3),
        ("jallpachd", 2),
        ("allui", 1),
        ("allpacml", 1),
        ("allpachdml", 1),
        ("parts", 1),
        ("savethumb", 1),
    ] {
        let packed = Archive::open(&root, name).unwrap();
        let original = Archive::open_file(&loose, name).unwrap();
        assert_eq!(original.entries().len(), packed.entries().len());
        let mut seen = std::collections::BTreeSet::new();
        for (i, e) in packed.entries().iter().enumerate() {
            if e.name.eq_ignore_ascii_case("NOFILE.EXISTS") || e.stored_sectors == 0 {
                continue;
            }
            let volume = e.offset >> 30;
            let crosses = ((e.offset + u64::from(e.stored_sectors) * 2048 - 1) >> 30) != volume;
            if !seen.insert(volume) && !crosses {
                continue;
            }
            let data = packed.raw(i).unwrap().unwrap();
            assert!(!data.is_empty());
            assert!(
                data == original.raw(i).unwrap().unwrap(),
                "{name} member {i}"
            );
        }
        assert_eq!(seen.len(), expected_volumes, "{name}");
    }
}
