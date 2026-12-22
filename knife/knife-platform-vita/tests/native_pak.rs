//! Explicit host smoke test: KNIFE_PAK_ASSETS points at the three volumes.
use knife_platform_vita::{asset_check, movie_geometry};
use std::path::PathBuf;

#[test]
#[ignore = "requires the matching 540p asset delivery"]
fn native_pak_startup() {
    let root = PathBuf::from(std::env::var_os("KNIFE_PAK_ASSETS").unwrap());
    let loose = PathBuf::from(std::env::var_os("KNIFE_LOOSE_ASSETS").unwrap());
    let (original, original_banks) = asset_check::check_assets_with_audio(&loose).unwrap();
    let (report, banks) = asset_check::check_assets_with_audio(&root).unwrap();
    assert_eq!(report, original);
    let original_banks = original_banks.unwrap();
    let banks = banks.unwrap();
    assert_eq!(banks.counts().iter().sum::<usize>(), 9471);
    assert!(
        knife_assets::extent(&root.join("voice.mrg"))
            .unwrap()
            .is_some()
    );
    for name in [
        "stream/A10_1DOT5_2_0000.ogg",
        "stream/silence2.ogg",
        "stream/M10.bgmstart.mrg",
    ] {
        let a = banks
            .entry(&root.join(name))
            .unwrap()
            .read_all(1 << 20)
            .unwrap();
        let b = original_banks
            .entry(&loose.join(name))
            .unwrap()
            .read_all(1 << 20)
            .unwrap();
        assert!(!a.is_empty() && a == b);
    }
    for name in ["logo.mp4", "opening_en.mp4", "opening_zc.mp4"] {
        let path = root.join("movie").join(name);
        let geometry = movie_geometry::read_file(path.to_str().unwrap()).unwrap();
        assert!(geometry.coded_width > 0);
    }
    for lang in ["en", "zc"] {
        let fonts = knife_assets::files(&root.join(lang)).unwrap();
        assert!(!knife_assets::read(&fonts[0]).unwrap().is_empty());
    }
    assert!(
        knife_assets::read_to_string(root.join("language-profile.txt"))
            .unwrap()
            .starts_with("knife-languages-v1")
    );
}
