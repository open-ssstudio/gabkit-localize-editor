use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpriteEntry {
    pub name: String,
    pub image_path: String,
    pub sheet_path: String,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub sheet_width: u32,
    pub sheet_height: u32,
}

pub fn load_sprite_catalog(root: &Path) -> std::io::Result<Vec<SpriteEntry>> {
    let paths = sprite_catalog_dependency_paths(root)?
        .into_iter()
        .map(|path| root.join(path))
        .collect::<Vec<_>>();

    let mut entries = BTreeMap::<(String, String), SpriteEntry>::new();
    for path in paths.iter().filter(|path| is_tpsheet(path)) {
        for entry in parse_tpsheet(root, path) {
            entries.insert((entry.image_path.clone(), entry.name.clone()), entry);
        }
    }
    for path in paths.iter().filter(|path| is_png_meta(path)) {
        for entry in parse_unity_meta(root, path) {
            entries.insert((entry.image_path.clone(), entry.name.clone()), entry);
        }
    }

    let mut catalog = entries.into_values().collect::<Vec<_>>();
    catalog.sort_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| a.image_path.cmp(&b.image_path))
            .then_with(|| a.sheet_path.cmp(&b.sheet_path))
    });
    Ok(catalog)
}

pub fn sprite_catalog_dependency_paths(root: &Path) -> std::io::Result<Vec<PathBuf>> {
    let sprites_dir = root.join("sprites");
    let metadata = match fs::symlink_metadata(&sprites_dir) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    if metadata.file_type().is_symlink() {
        return Ok(Vec::new());
    }

    let mut paths = Vec::new();
    collect_sprite_dependency_paths(&sprites_dir, &mut paths)?;
    for path in &mut paths {
        *path = path.strip_prefix(root).unwrap_or(path).to_path_buf();
    }
    paths.sort();
    Ok(paths)
}

fn collect_sprite_dependency_paths(dir: &Path, paths: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_symlink() {
            continue;
        }
        let path = entry.path();
        if file_type.is_dir() {
            collect_sprite_dependency_paths(&path, paths)?;
        } else if file_type.is_file() && is_sprite_dependency(&path) {
            paths.push(path);
        }
    }
    Ok(())
}

fn is_sprite_dependency(path: &Path) -> bool {
    is_tpsheet(path)
        || is_png_meta(path)
        || path.extension().and_then(|extension| extension.to_str()) == Some("png")
}

fn is_tpsheet(path: &Path) -> bool {
    path.extension().and_then(|extension| extension.to_str()) == Some("tpsheet")
}

fn is_png_meta(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.ends_with(".png.meta"))
}

fn parse_tpsheet(root: &Path, sheet_path: &Path) -> Vec<SpriteEntry> {
    let Ok(text) = fs::read_to_string(sheet_path) else {
        return Vec::new();
    };
    let mut texture = None::<String>;
    let mut sheet_width = 0u32;
    let mut sheet_height = 0u32;
    let mut entries = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(value) = line.strip_prefix(":texture=") {
            texture = Some(value.trim().to_string());
            continue;
        }
        if let Some(value) = line.strip_prefix(":size=") {
            let mut parts = value.split('x');
            sheet_width = parts.next().and_then(|item| item.parse().ok()).unwrap_or(0);
            sheet_height = parts.next().and_then(|item| item.parse().ok()).unwrap_or(0);
            continue;
        }
        if line.starts_with(':') {
            continue;
        }
        let Some(texture) = texture.as_deref() else {
            continue;
        };
        let fields = line.split(';').map(str::trim).collect::<Vec<_>>();
        if fields.len() < 5 || fields[0].is_empty() {
            continue;
        }
        entries.push(SpriteEntry {
            name: fields[0].to_string(),
            image_path: relative_path(root, &sheet_path.parent().unwrap_or(root).join(texture)),
            sheet_path: relative_path(root, sheet_path),
            x: fields[1].parse().unwrap_or(0),
            y: fields[2].parse().unwrap_or(0),
            width: fields[3].parse().unwrap_or(0),
            height: fields[4].parse().unwrap_or(0),
            sheet_width,
            sheet_height,
        });
    }
    entries
}

fn parse_unity_meta(root: &Path, meta_path: &Path) -> Vec<SpriteEntry> {
    let Ok(text) = fs::read_to_string(meta_path) else {
        return Vec::new();
    };
    let Some(sprites_start) = unity_sprites_start(&text) else {
        return Vec::new();
    };
    let records = parse_unity_sprite_records(&text, sprites_start);
    if records.is_empty() {
        return Vec::new();
    }

    let image_path = meta_path.with_extension("");
    let fallback_width = records
        .iter()
        .map(|record| record.x.saturating_add(record.width))
        .max()
        .unwrap_or(0);
    let fallback_height = records
        .iter()
        .map(|record| record.y.saturating_add(record.height))
        .max()
        .unwrap_or(0);
    let (sheet_width, sheet_height) =
        png_dimensions(&image_path).unwrap_or((fallback_width, fallback_height));

    records
        .into_iter()
        .map(|record| SpriteEntry {
            name: record.name,
            image_path: relative_path(root, &image_path),
            sheet_path: relative_path(root, meta_path),
            x: record.x,
            y: record.y,
            width: record.width,
            height: record.height,
            sheet_width,
            sheet_height,
        })
        .collect()
}

#[derive(Default)]
struct UnitySpriteRecord {
    name: Option<String>,
    x: Option<u32>,
    y: Option<u32>,
    width: Option<u32>,
    height: Option<u32>,
}

struct CompleteUnitySpriteRecord {
    name: String,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

fn unity_sprites_start(text: &str) -> Option<usize> {
    let lines = text.lines().collect::<Vec<_>>();
    let mut texture_importer_indent = None::<usize>;
    let mut sprite_mode = None::<&str>;
    let mut sprite_sheet_indent = None;
    let mut sprites_start = None;
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = leading_spaces(line);
        if trimmed == "TextureImporter:" {
            texture_importer_indent = Some(indent);
            sprite_mode = None;
            sprite_sheet_indent = None;
            sprites_start = None;
            continue;
        }
        let Some(importer_indent) = texture_importer_indent else {
            continue;
        };
        if indent <= importer_indent {
            break;
        }

        if indent == importer_indent + 2 {
            let Some((key, value)) = yaml_key_value(trimmed) else {
                sprite_sheet_indent = None;
                continue;
            };
            match key {
                "spriteMode" => sprite_mode = Some(value),
                "spriteSheet" if value.is_empty() => sprite_sheet_indent = Some(indent),
                _ => sprite_sheet_indent = None,
            }
            continue;
        }
        if let Some(sheet_indent) = sprite_sheet_indent {
            if indent <= sheet_indent {
                sprite_sheet_indent = None;
            } else if indent == sheet_indent + 2
                && yaml_key_value(trimmed)
                    .is_some_and(|(key, value)| key == "sprites" && value.is_empty())
            {
                sprites_start = Some(index);
            }
        }
    }
    (sprite_mode == Some("2"))
        .then_some(sprites_start)
        .flatten()
}

fn parse_unity_sprite_records(text: &str, sprites_start: usize) -> Vec<CompleteUnitySpriteRecord> {
    let lines = text.lines().collect::<Vec<_>>();
    let sprites_indent = leading_spaces(lines[sprites_start]);
    let mut records = Vec::new();
    let mut current = None::<UnitySpriteRecord>;
    let mut entry_indent = 0usize;
    let mut rect_indent = None::<usize>;

    for line in lines.into_iter().skip(sprites_start + 1) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = leading_spaces(line);
        if let Some(item) = trimmed.strip_prefix("- ") {
            if indent < sprites_indent {
                break;
            }
            push_complete_unity_record(&mut records, current.take());
            current = Some(UnitySpriteRecord::default());
            entry_indent = indent;
            rect_indent = None;
            parse_unity_entry_field(
                current.as_mut().unwrap(),
                item,
                indent + 2,
                entry_indent,
                &mut rect_indent,
            );
            continue;
        }
        if current.is_none() {
            if indent <= sprites_indent {
                break;
            }
            continue;
        }
        if indent <= entry_indent {
            break;
        }
        parse_unity_entry_field(
            current.as_mut().unwrap(),
            trimmed,
            indent,
            entry_indent,
            &mut rect_indent,
        );
    }
    push_complete_unity_record(&mut records, current);
    records
}

fn parse_unity_entry_field(
    record: &mut UnitySpriteRecord,
    text: &str,
    indent: usize,
    entry_indent: usize,
    rect_indent: &mut Option<usize>,
) {
    let Some((key, value)) = yaml_key_value(text) else {
        return;
    };
    if indent == entry_indent + 2 {
        *rect_indent = if key == "rect" && value.is_empty() {
            Some(indent)
        } else {
            None
        };
        if key == "name" {
            record.name = yaml_string(value);
        }
        return;
    }
    if rect_indent.is_some_and(|rect_indent| indent > rect_indent) {
        let target = match key {
            "x" => &mut record.x,
            "y" => &mut record.y,
            "width" => &mut record.width,
            "height" => &mut record.height,
            _ => return,
        };
        *target = value.parse().ok();
    }
}

fn push_complete_unity_record(
    records: &mut Vec<CompleteUnitySpriteRecord>,
    record: Option<UnitySpriteRecord>,
) {
    let Some(UnitySpriteRecord {
        name: Some(name),
        x: Some(x),
        y: Some(y),
        width: Some(width),
        height: Some(height),
    }) = record
    else {
        return;
    };
    if name.is_empty() {
        return;
    }
    records.push(CompleteUnitySpriteRecord {
        name,
        x,
        y,
        width,
        height,
    });
}

fn yaml_key_value(text: &str) -> Option<(&str, &str)> {
    let (key, value) = text.split_once(':')?;
    Some((key.trim(), value.trim()))
}

fn leading_spaces(text: &str) -> usize {
    text.len() - text.trim_start_matches(' ').len()
}

fn yaml_string(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
        return Some(
            value[1..value.len() - 1]
                .replace("\\\"", "\"")
                .replace("\\\\", "\\"),
        );
    }
    if value.len() >= 2 && value.starts_with('\'') && value.ends_with('\'') {
        return Some(value[1..value.len() - 1].replace("''", "'"));
    }
    Some(value.to_string())
}

fn png_dimensions(path: &Path) -> Option<(u32, u32)> {
    let mut file = fs::File::open(path).ok()?;
    let mut header = [0u8; 24];
    file.read_exact(&mut header).ok()?;
    if header[..8] != [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]
        || header[8..12] != 13u32.to_be_bytes()
        || &header[12..16] != b"IHDR"
    {
        return None;
    }
    let width = u32::from_be_bytes(header[16..20].try_into().ok()?);
    let height = u32::from_be_bytes(header[20..24].try_into().ok()?);
    (width > 0 && height > 0).then_some((width, height))
}

fn relative_path(root: &Path, path: &Path) -> String {
    let root = lexical_normalize(root);
    let path = lexical_normalize(path);
    path.strip_prefix(&root)
        .unwrap_or(&path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn lexical_normalize(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(
                    normalized.components().next_back(),
                    Some(Component::Normal(_))
                ) {
                    normalized.pop();
                } else if !normalized.has_root() {
                    normalized.push(component.as_os_str());
                }
            }
            _ => normalized.push(component.as_os_str()),
        }
    }
    normalized
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_merges_sources_and_prefers_unity_metadata() {
        let root = tempfile::tempdir().unwrap();
        let sprites_dir = root.path().join("sprites");
        fs::create_dir(&sprites_dir).unwrap();
        fs::write(
            sprites_dir.join("atlas.tpsheet"),
            ":texture=atlas.png\n:size=32x32\nshared;1;2;3;4\nlegacy_only;2;3;4;5\n",
        )
        .unwrap();
        fs::write(
            sprites_dir.join("atlas.png.meta"),
            multiple_sprite_meta(
                r#"    - serializedVersion: 2
      name: shared
      rect:
        serializedVersion: 2
        x: 7
        y: 8
        width: 9
        height: 10
    - serializedVersion: 2
      name: unity_only
      rect:
        x: 11
        y: 12
        width: 13
        height: 14"#,
            ),
        )
        .unwrap();
        fs::write(sprites_dir.join("atlas.png"), png_header(64, 48)).unwrap();

        let catalog = load_sprite_catalog(root.path()).unwrap();

        assert_eq!(
            catalog
                .iter()
                .map(|entry| entry.name.as_str())
                .collect::<Vec<_>>(),
            vec!["legacy_only", "shared", "unity_only"]
        );
        let shared = catalog.iter().find(|entry| entry.name == "shared").unwrap();
        assert_eq!(
            (shared.x, shared.y, shared.width, shared.height),
            (7, 8, 9, 10)
        );
        assert_eq!((shared.sheet_width, shared.sheet_height), (64, 48));
        assert_eq!(shared.image_path, "sprites/atlas.png");
        assert_eq!(shared.sheet_path, "sprites/atlas.png.meta");
    }

    #[test]
    fn catalog_discovers_nested_unity_and_texturepacker_metadata() {
        let root = tempfile::tempdir().unwrap();
        let unity_dir = root.path().join("sprites/ui/icons");
        let texturepacker_dir = root.path().join("sprites/legacy/items");
        fs::create_dir_all(&unity_dir).unwrap();
        fs::create_dir_all(&texturepacker_dir).unwrap();
        fs::write(
            unity_dir.join("atlas.png.meta"),
            multiple_sprite_meta(
                r#"    - name: nested_unity
      rect:
        x: 7
        y: 8
        width: 9
        height: 10"#,
            ),
        )
        .unwrap();
        fs::write(unity_dir.join("atlas.png"), png_header(96, 80)).unwrap();
        fs::write(
            texturepacker_dir.join("items.tpsheet"),
            ":texture=items.png\n:size=40x50\nnested_legacy;1;2;3;4\n",
        )
        .unwrap();

        let catalog = load_sprite_catalog(root.path()).unwrap();

        assert_eq!(
            catalog
                .iter()
                .map(|entry| entry.name.as_str())
                .collect::<Vec<_>>(),
            vec!["nested_legacy", "nested_unity"]
        );
        assert_eq!(catalog[0].image_path, "sprites/legacy/items/items.png");
        assert_eq!(catalog[0].sheet_path, "sprites/legacy/items/items.tpsheet");
        assert_eq!(catalog[1].image_path, "sprites/ui/icons/atlas.png");
        assert_eq!(catalog[1].sheet_path, "sprites/ui/icons/atlas.png.meta");
        assert_eq!((catalog[1].sheet_width, catalog[1].sheet_height), (96, 80));
    }

    #[test]
    fn dependency_paths_are_recursive_relative_filtered_and_sorted() {
        let root = tempfile::tempdir().unwrap();
        let nested_dir = root.path().join("sprites/ui/icons");
        fs::create_dir_all(&nested_dir).unwrap();
        fs::write(nested_dir.join("atlas.png.meta"), "TextureImporter:\n").unwrap();
        fs::write(nested_dir.join("atlas.png"), png_header(64, 48)).unwrap();
        fs::write(nested_dir.join("atlas.tpsheet"), ":texture=atlas.png\n").unwrap();
        fs::write(nested_dir.join("notes.txt"), "not a sprite dependency").unwrap();

        let paths = sprite_catalog_dependency_paths(root.path())
            .unwrap()
            .into_iter()
            .map(|path| path.to_string_lossy().replace('\\', "/"))
            .collect::<Vec<_>>();

        assert_eq!(
            paths,
            vec![
                "sprites/ui/icons/atlas.png",
                "sprites/ui/icons/atlas.png.meta",
                "sprites/ui/icons/atlas.tpsheet"
            ]
        );
    }

    #[test]
    fn catalog_ignores_malformed_and_single_sprite_metadata() {
        let root = tempfile::tempdir().unwrap();
        let sprites_dir = root.path().join("sprites");
        fs::create_dir(&sprites_dir).unwrap();
        fs::write(
            sprites_dir.join("single.png.meta"),
            "TextureImporter:\n  spriteMode: 1\n  spriteSheet:\n    sprites:\n    - name: must_not_load\n      rect:\n        x: 0\n        y: 0\n        width: 10\n        height: 10\n",
        )
        .unwrap();
        fs::write(
            sprites_dir.join("broken.png.meta"),
            "name: not_a_sprite_record\nrect: nope\n",
        )
        .unwrap();

        assert!(load_sprite_catalog(root.path()).unwrap().is_empty());
    }

    #[test]
    fn unity_catalog_requires_direct_texture_importer_keys() {
        let root = tempfile::tempdir().unwrap();
        let sprites_dir = root.path().join("sprites");
        fs::create_dir(&sprites_dir).unwrap();
        fs::write(
            sprites_dir.join("conflicting.png.meta"),
            "TextureImporter:\n  spriteMode: 1\n  nested:\n    spriteMode: 2\n  spriteSheet:\n    sprites:\n    - name: wrong_mode\n      rect:\n        x: 0\n        y: 0\n        width: 1\n        height: 1\n",
        )
        .unwrap();
        fs::write(
            sprites_dir.join("nested.png.meta"),
            "TextureImporter:\n  spriteMode: 2\n  nested:\n    spriteSheet:\n      sprites:\n      - name: wrong_path\n        rect:\n          x: 0\n          y: 0\n          width: 1\n          height: 1\n",
        )
        .unwrap();

        assert!(load_sprite_catalog(root.path()).unwrap().is_empty());
    }

    #[test]
    fn catalog_normalizes_equivalent_image_paths_before_merging() {
        let root = tempfile::tempdir().unwrap();
        let sprites_dir = root.path().join("sprites");
        fs::create_dir(&sprites_dir).unwrap();
        fs::write(
            sprites_dir.join("atlas.tpsheet"),
            ":texture=subdir/../atlas.png\n:size=10x10\nshared;1;1;2;2\n",
        )
        .unwrap();
        fs::write(
            sprites_dir.join("atlas.png.meta"),
            multiple_sprite_meta(
                r#"    - name: shared
      rect:
        x: 3
        y: 4
        width: 5
        height: 6"#,
            ),
        )
        .unwrap();

        let catalog = load_sprite_catalog(root.path()).unwrap();

        assert_eq!(catalog.len(), 1);
        assert_eq!(catalog[0].sheet_path, "sprites/atlas.png.meta");
        assert_eq!(catalog[0].image_path, "sprites/atlas.png");
    }

    #[test]
    fn unity_catalog_falls_back_to_maximum_sprite_bounds() {
        let root = tempfile::tempdir().unwrap();
        let sprites_dir = root.path().join("sprites");
        fs::create_dir(&sprites_dir).unwrap();
        fs::write(
            sprites_dir.join("missing.png.meta"),
            multiple_sprite_meta(
                r#"    - name: bounded
      rect:
        x: 5
        y: 4
        width: 7
        height: 9"#,
            ),
        )
        .unwrap();
        fs::write(
            sprites_dir.join("missing.png"),
            png_header_with_length(99, 80, 70),
        )
        .unwrap();

        let catalog = load_sprite_catalog(root.path()).unwrap();

        assert_eq!(catalog.len(), 1);
        assert_eq!((catalog[0].sheet_width, catalog[0].sheet_height), (12, 13));
    }

    #[test]
    fn tpsheet_only_catalog_keeps_existing_fields() {
        let root = tempfile::tempdir().unwrap();
        let sprites_dir = root.path().join("sprites");
        fs::create_dir(&sprites_dir).unwrap();
        fs::write(
            sprites_dir.join("legacy.tpsheet"),
            ":texture=legacy.png\n:size=40x50\nlegacy;1;2;3;4\n",
        )
        .unwrap();

        assert_eq!(
            load_sprite_catalog(root.path()).unwrap(),
            vec![SpriteEntry {
                name: "legacy".to_string(),
                image_path: "sprites/legacy.png".to_string(),
                sheet_path: "sprites/legacy.tpsheet".to_string(),
                x: 1,
                y: 2,
                width: 3,
                height: 4,
                sheet_width: 40,
                sheet_height: 50,
            }]
        );
    }

    #[test]
    fn repository_unity_fixture_uses_meta_rectangles_and_png_dimensions() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../example/6p05");

        let catalog = load_sprite_catalog(&root).unwrap();

        assert_eq!(catalog.len(), 34);
        let attack = catalog
            .iter()
            .find(|entry| entry.name == "icon_attack")
            .unwrap();
        assert_eq!(
            (attack.x, attack.y, attack.width, attack.height),
            (1, 407, 56, 56)
        );
        assert_eq!((attack.sheet_width, attack.sheet_height), (464, 464));
        assert_eq!(attack.sheet_path, "sprites/icon.png.meta");
    }

    fn multiple_sprite_meta(sprites: &str) -> String {
        format!("TextureImporter:\n  spriteMode: 2\n  spriteSheet:\n    sprites:\n{sprites}\n")
    }

    fn png_header(width: u32, height: u32) -> Vec<u8> {
        png_header_with_length(13, width, height)
    }

    fn png_header_with_length(length: u32, width: u32, height: u32) -> Vec<u8> {
        let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        bytes.extend_from_slice(&length.to_be_bytes());
        bytes.extend_from_slice(b"IHDR");
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes
    }
}
