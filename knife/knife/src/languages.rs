//! Optional distribution language policy. Save/script IDs remain the original IDs.
use anyhow::{Context, Result, ensure};
use knife_core::format::script::ScriptText;
use std::{collections::HashMap, fs::File, io::{Read, Seek, SeekFrom}, path::{Path, PathBuf}};

pub struct Profile {
    ids: Vec<usize>,
    pub aliases: HashMap<String, Vec<String>>,
    pub japanese: Option<Japanese>,
}

impl Profile {
    pub fn load(root: &Path) -> Result<Option<Self>> {
        let path = root.join("language-profile.txt");
        if !knife_assets::exists(&path) { return Ok(None); }
        let text = knife_assets::read_to_string(path).context("reading language profile")?;
        let mut lines = text.lines();
        ensure!(lines.next() == Some("knife-languages-v1"), "unknown language profile");
        let mut ids = lines.map(|line| {
            line.split('\t').next().context("missing language ID")?.parse::<usize>().context("invalid language ID")
        }).collect::<Result<Vec<_>>>()?;
        ensure!(ids == [1, 2], "this compact profile requires English 1 and Chengkong Chinese 2");
        let mut aliases: HashMap<String, Vec<String>> = HashMap::new();
        for line in knife_assets::read_to_string(root.join("ui-aliases.tsv")).context("reading UI aliases")?.lines() {
            let (base, name) = line.split_once('\t').context("invalid UI alias")?;
            aliases.entry(base.to_ascii_uppercase()).or_default().push(name.to_string());
        }
        let japanese = match knife_assets::manifest_sha256() {
            Some(binding) => Japanese::load(root.with_file_name("language-ja.mrg"), &binding)?,
            None => None,
        };
        if japanese.is_some() { ids.push(0); }
        Ok(Some(Self { ids, aliases, japanese }))
    }

    pub fn resolve(&self, word: i16, system: i16) -> usize {
        let id = if word < 0 || word > 3 { system } else { word };
        if id == 0 && self.japanese.is_some() { return 0; }
        if id == 2 || id == 3 { 2 } else { 1 }
    }

    pub fn slot(&self, id: usize) -> usize {
        // The base UI and image strips still have their two original slots.
        usize::from(id == 2)
    }

    pub fn cycle(&self, id: usize, forward: bool) -> i16 {
        let slot = self.ids.iter().position(|&value| value == id).unwrap_or(0);
        self.ids[(slot + if forward { 1 } else { self.ids.len() - 1 }) % self.ids.len()] as i16
    }
}

/// Additional story text and font bound to a specific, unchanged base PAK set.
pub struct Japanese {
    text: Vec<u8>,
    offset_bytes: usize,
    font_path: PathBuf,
    font_bytes: usize,
}

impl Japanese {
    const HEADER: usize = 84;

    fn load(path: PathBuf, binding: &str) -> Result<Option<Self>> {
        let mut file = match File::open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error).context("opening Japanese language pack"),
        };
        let mut header = [0; Self::HEADER];
        file.read_exact(&mut header).context("reading Japanese language header")?;
        ensure!(&header[..8] == b"KNIFEJA1" && &header[8..72] == binding.as_bytes(),
            "Japanese language pack belongs to a different asset delivery");
        let size = |offset| u32::from_le_bytes(header[offset..offset + 4].try_into().unwrap()) as usize;
        let (offset_bytes, text_bytes, font_bytes) = (size(72), size(76), size(80));
        ensure!((4..=1024 * 1024).contains(&offset_bytes) && offset_bytes % 4 == 0
            && (1..=8 * 1024 * 1024).contains(&text_bytes) && (4..=16 * 1024 * 1024).contains(&font_bytes)
            && file.metadata()?.len() == (Self::HEADER + offset_bytes + text_bytes + font_bytes) as u64,
            "invalid Japanese language pack sizes");
        let mut text = vec![0; offset_bytes + text_bytes];
        file.read_exact(&mut text).context("reading Japanese script")?;
        std::str::from_utf8(&text[offset_bytes..]).context("Japanese script is not UTF-8")?;
        let mut font_magic = [0; 4];
        file.read_exact(&mut font_magic)?;
        ensure!(&font_magic == b"OTTO", "Japanese language pack requires an OpenType font");
        Ok(Some(Self { text, offset_bytes, font_path: path, font_bytes }))
    }

    pub fn text(&self) -> ScriptText {
        let (offsets, text) = self.text.split_at(self.offset_bytes);
        ScriptText::from_blocks(offsets, text)
    }

    pub fn font(&self) -> Result<Vec<u8>> {
        let mut file = File::open(&self.font_path).context("opening Japanese font")?;
        file.seek(SeekFrom::Start((Self::HEADER + self.text.len()) as u64))?;
        let mut font = vec![0; self.font_bytes];
        file.read_exact(&mut font).context("reading Japanese font")?;
        Ok(font)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn profile() -> Profile { Profile { ids: vec![1, 2], aliases: HashMap::new(), japanese: None } }
    #[test]
    fn legacy_save_ids_are_mapped_without_renumbering_chengkong() {
        let p = profile();
        assert_eq!((p.resolve(1, 0), p.resolve(2, 0)), (1, 2));
        assert_eq!((p.resolve(0, 0), p.resolve(3, 0)), (1, 2));
        assert_eq!((p.resolve(-1, 3), p.resolve(-1, 0)), (2, 1));
        assert_eq!((p.slot(1), p.slot(2)), (0, 1));
    }
    #[test]
    fn language_arrows_visit_only_english_and_chengkong_in_both_directions() {
        let p = profile();
        for forward in [false, true] {
            assert_eq!(p.cycle(1, forward), 2);
            assert_eq!(p.cycle(2, forward), 1);
        }
    }
    #[test]
    fn japanese_uses_its_own_text_but_keeps_the_two_base_ui_slots() {
        let mut p = profile();
        p.ids.push(0);
        p.japanese = Some(Japanese {
            text: [b"\0\0\0\0".as_slice(), "日本語".as_bytes()].concat(),
            offset_bytes: 4,
            font_path: PathBuf::new(),
            font_bytes: 0,
        });
        assert_eq!((p.resolve(0, 2), p.resolve(-1, 2), p.resolve(3, 0)), (0, 2, 2));
        assert_eq!((p.slot(0), p.slot(1), p.slot(2)), (0, 0, 1));
        assert_eq!((p.cycle(2, true), p.cycle(0, true), p.cycle(1, true)), (0, 1, 2));
        assert_eq!((p.cycle(1, false), p.cycle(0, false), p.cycle(2, false)), (0, 2, 1));
        assert_eq!(p.japanese.unwrap().text().get(0), Some("日本語"));
    }
}
