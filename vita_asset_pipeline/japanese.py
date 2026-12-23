"""Build the Japanese story and UI companion archives for a validated delivery."""
from __future__ import annotations

import importlib.util
from pathlib import Path
import tempfile

from .pak import pack as pack_paks


def _load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise ValueError(f"Cannot load Japanese packer: {path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def pack(assets: Path, romfs: Path, ui_export: Path, delivery: Path,
         inventory: dict, story_packer: Path, ui_packer: Path) -> None:
    """Create language-ja.mrg and language-ja-ui/ without replacing existing files."""
    if not (romfs / "script_text.mrg").is_file() or not (romfs / "ja" / "FOT-MatissePro-B.otf").is_file():
        raise ValueError("Japanese RomFS must contain script_text.mrg and ja/FOT-MatissePro-B.otf")
    if not (ui_export / "manifest.json").is_file():
        raise ValueError("Japanese UI source must be a PNG export with manifest.json")
    delivery.mkdir(parents=True, exist_ok=True)
    story_path = delivery / "language-ja.mrg"
    ui_path = delivery / "language-ja-ui"
    if story_path.exists() or ui_path.exists():
        raise ValueError("Japanese add-on output already exists; remove or choose a new delivery directory")
    story = _load("mofa_pack_japanese_story", story_packer)
    ui = _load("mofa_pack_japanese_ui", ui_packer)
    delivery.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="mofa-ja-output-") as temporary:
        staging = Path(temporary)
        base_paks = staging / "base-paks"
        pack_paks(assets, base_paks, inventory)
        staged_story = staging / "language-ja.mrg"
        staged_ui = staging / "language-ja-ui"
        story.pack(romfs, base_paks, staged_story)
        ui.pack(ui_export, staged_ui)
        story_path = delivery / "language-ja.mrg"
        ui_path = delivery / "language-ja-ui"
        if story_path.exists() or ui_path.exists():
            raise ValueError("Japanese add-on output already exists; remove or choose a new delivery directory")
        staged_story.rename(story_path)
        try:
            staged_ui.rename(ui_path)
        except Exception:
            story_path.unlink(missing_ok=True)
            raise
    print(f"Japanese add-ons created: {delivery / 'language-ja.mrg'} and {delivery / 'language-ja-ui'}")