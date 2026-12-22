use knife_audio::bfsar::SoundArchive;
use std::path::PathBuf;

#[test]
#[ignore = "requires matching KNIFE_PAK_ASSETS and KNIFE_LOOSE_ASSETS"]
fn packed_bfsar_matches_loose() {
    let root = PathBuf::from(std::env::var_os("KNIFE_PAK_ASSETS").unwrap());
    let loose = PathBuf::from(std::env::var_os("KNIFE_LOOSE_ASSETS").unwrap());
    assert!(knife_assets::mount(&root).unwrap());
    let packed = SoundArchive::open_file(&root.join("witch.bfsar")).unwrap();
    let original = SoundArchive::open_file(&loose.join("witch.bfsar")).unwrap();
    assert_eq!(packed.sound_count(), original.sound_count());
    for item in [0x10024fe, 0x10024ff, 0x1002509] {
        let a = packed.load_wave_sound_id(item).unwrap();
        let b = original.load_wave_sound_id(item).unwrap();
        assert!(!a.frames.is_empty() && a.frames == b.frames);
        assert_eq!(a.sample_rate, b.sample_rate);
    }
}
