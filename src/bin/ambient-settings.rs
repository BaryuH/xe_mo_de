//! Own only the Terminal properties changed by the artwork, never the whole settings file.
use jsonc_parser::{
    ParseOptions,
    cst::{CstObject, CstRootNode},
};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
};
type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;
const PROFILES: [&str; 2] = [
    "{61c54bbd-c2c6-5271-96e7-009a87ff44bf}",
    "{0caa0dad-35be-5f56-a8ff-afceeeaa6101}",
];
const SHADER: &str = "experimental.pixelShaderPath";
const TEXTURE: &str = "experimental.pixelShaderImagePath";
const FIELDS: [&str; 4] = [SHADER, TEXTURE, "backgroundImage", "opacity"];
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn settings() -> Result<PathBuf> {
    let local = PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("Missing LOCALAPPDATA")?);
    [
        r"Packages\Microsoft.WindowsTerminal_8wekyb3d8bbwe\LocalState\settings.json",
        r"Microsoft\Windows Terminal\settings.json",
    ]
    .into_iter()
    .map(|p| local.join(p))
    .find(|p| p.is_file())
    .ok_or_else(|| "Open Windows Terminal (stable) once, then try again.".into())
}
fn property(obj: &CstObject, key: &str) -> Option<Value> {
    obj.get(key)?.value()?.to_serde_value()
}
fn set(obj: &CstObject, key: &str, next: Option<&Value>) -> Result<()> {
    let found = obj.get(key);
    let replacement = match next {
        Some(Value::String(s)) => jsonc_parser::json!(s.as_str()),
        Some(Value::Null) => jsonc_parser::json!(null),
        Some(Value::Number(n)) => jsonc_parser::json!(n.as_u64().ok_or("Invalid opacity")?),
        None => {
            if let Some(p) = found {
                p.remove()
            };
            return Ok(());
        }
        _ => return Err(format!("Unexpected {key} value. No changes written.").into()),
    };
    match found {
        Some(p) => p.set_value(replacement),
        None => {
            obj.append(key, replacement);
        }
    }
    Ok(())
}

// The saved map is sparse: the absence of a property differs from JSON null.
fn patch(text: &str, state: &mut Value, art: Option<&Value>) -> Result<String> {
    let bom = text.starts_with('\u{feff}');
    let root = CstRootNode::parse(
        text.trim_start_matches('\u{feff}'),
        &ParseOptions::default(),
    )?;
    let profiles = root
        .object_value()
        .and_then(|o| o.object_value("profiles"))
        .ok_or("Missing profiles")?;
    let opacity = profiles
        .object_value("defaults")
        .and_then(|o| property(&o, "opacity"));
    let entries = profiles
        .array_value("list")
        .ok_or("Missing profiles.list in Terminal settings")?
        .elements();
    let mut matched = 0;
    for guid in PROFILES {
        let Some(profile) = entries.iter().filter_map(|n| n.as_object()).find(|p| {
            property(p, "guid")
                .is_some_and(|s| s.as_str().is_some_and(|v| v.eq_ignore_ascii_case(guid)))
        }) else {
            continue;
        };
        matched += 1;
        let saved = &mut state[guid];
        if saved.is_null() {
            *saved = json!({"original":{},"last":{}});
        }
        let mut requested = art.cloned();
        // Opaque profiles give the shader no backdrop. Respect existing translucency
        // and keep the restore point through subsequent scene switches and Off.
        if let Some(target) = &mut requested {
            let original = property(&profile, "opacity");
            let visible = original
                .as_ref()
                .or(opacity.as_ref())
                .and_then(Value::as_u64)
                .unwrap_or(100)
                < 100;
            if !visible && target[SHADER] != "" {
                target["opacity"] = json!(85);
            } else if let Some(value) = original {
                target["opacity"] = value;
            }
        }
        for key in FIELDS {
            let current = property(&profile, key);
            if key == "opacity"
                && current
                    .as_ref()
                    .is_some_and(|v| !v.is_null() && !v.is_u64())
            {
                return Err("Expected an integer opacity".into());
            }
            if key != "opacity" && !matches!(current, None | Some(Value::Null | Value::String(_))) {
                return Err(format!("Invalid {key} in {guid}").into());
            }
            let last = saved["last"].get(key);
            let next = if let Some(changes) = &requested {
                if last != current.as_ref() {
                    // A manual change made since the last switch becomes the new restore point.
                    if let Some(value) = current.as_ref() {
                        saved["original"][key] = value.clone()
                    } else {
                        saved["original"]
                            .as_object_mut()
                            .ok_or("Invalid restore point")?
                            .remove(key);
                    }
                }
                changes.get(key)
            } else if last == current.as_ref() {
                saved["original"].get(key)
            } else {
                continue;
            };
            if next != current.as_ref() {
                set(&profile, key, next)?;
            }
        }
        if let Some(next) = requested {
            saved["last"] = next
        }
    }
    if matched == 0 && art.is_some() {
        return Err("No standard CMD or Windows PowerShell profile found".into());
    }
    let mut data = root.to_string();
    if bom {
        data.insert(0, '\u{feff}');
    }
    Ok(data)
}
fn replace(path: &Path, data: &[u8], expected: Option<&[u8]>) -> Result<()> {
    let temp = path.with_extension(format!("ambient-{}.tmp", std::process::id()));
    let mut out = fs::File::create_new(&temp)?;
    let result = (|| -> Result<()> {
        out.write_all(data)?;
        out.sync_all()?;
        drop(out);
        if let Some(old) = expected
            && fs::read(path)? != old
        {
            return Err("Terminal settings changed while saving. Try again.".into());
        }
        fs::rename(&temp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
fn change(home: &Path, art: Option<&Value>) -> Result<()> {
    let backup = home.join("restore.json");
    if art.is_none() && !backup.try_exists()? {
        return Ok(());
    }
    let mut state: Value = if backup.try_exists()? {
        serde_json::from_slice(&fs::read(&backup)?)?
    } else {
        json!({})
    };
    let path = settings()?;
    let original = fs::read_to_string(&path)?;
    let data = patch(&original, &mut state, art)?;
    if art.is_some() {
        replace(&backup, &serde_json::to_vec_pretty(&state)?, None)?;
    }
    if data != original {
        replace(&path, data.as_bytes(), Some(original.as_bytes()))?;
    }
    if art.is_none() {
        fs::remove_file(backup)?;
    }
    Ok(())
}
fn apply(home: &Path, id: &str) -> Result<()> {
    if !ambient::THEMES.iter().any(|s| s.id == id) {
        return Err("Unknown theme. Use ambient --list.".into());
    }
    // Reef has its own continuous, independently scrolling layers. Other
    // scenes use the moving cell atlas baked by ambient-wallpaper.
    let (shader, texture) = if id == "reef" {
        (home.join("reef.hlsl"), home.join("reef.png"))
    } else {
        let dir = home.join("cache").join(VERSION);
        fs::create_dir_all(&dir)?;
        (home.join("ambient.hlsl"), dir.join(format!("{id}.png")))
    };
    if !shader.is_file() || (id == "reef" && !texture.is_file()) {
        return Err("Missing background files. Run setup again.".into());
    }
    if !texture.is_file() {
        println!("Drawing {id} for the first time...");
        let status = Command::new(home.join("ambient-wallpaper.exe"))
            .arg(id)
            .arg(&texture)
            .status()?;
        if !status.success() {
            return Err("Could not draw the background".into());
        }
    }
    change(
        home,
        Some(&json!({(SHADER):shader,(TEXTURE):texture,"backgroundImage":""})),
    )
}
fn clean(home: &Path) -> Result<()> {
    let root = home.join("cache");
    if !root.try_exists()? {
        return Ok(());
    }
    for entry in fs::read_dir(&root)? {
        let dir = entry?;
        if !dir.file_type()?.is_dir()
            || !dir
                .file_name()
                .to_string_lossy()
                .chars()
                .all(|c| c.is_ascii_digit() || c == '.')
        {
            continue;
        }
        for theme in ambient::THEMES {
            let file = dir.path().join(format!("{}.png", theme.id));
            if file.try_exists()? {
                fs::remove_file(file)?;
            }
        }
        if fs::read_dir(dir.path())?.next().is_none() {
            fs::remove_dir(dir.path())?;
        }
    }
    if fs::read_dir(&root)?.next().is_none() {
        fs::remove_dir(root)?;
    }
    Ok(())
}
fn run() -> Result<()> {
    let path = env::current_exe()?;
    let home = path.parent().unwrap();
    let mut args = env::args().skip(1);
    let guard = fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(home.join("ambient.lock"))?;
    guard
        .try_lock()
        .map_err(|_| "Another settings change is in progress")?;
    match (args.next().as_deref(), args.next(), args.next()) {
        (Some("apply"), Some(id), None) => apply(home, &id)?,
        (Some("off"), None, None) => change(
            home,
            Some(&json!({(SHADER):"",(TEXTURE):"","backgroundImage":""})),
        )?,
        (Some("restore"), None, None) => change(home, None)?,
        (Some("uninstall"), None, None) => {
            change(home, None)?;
            clean(home)?;
        }
        _ => return Err("Expected apply <id>, off, restore or uninstall".into()),
    }
    println!("Done. Open a new Windows Terminal tab if needed.");
    Ok(())
}
fn main() -> io::Result<()> {
    run().map_err(|e| io::Error::other(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switch_and_restore() {
        let text = format!(
            "\u{feff}{{// keep me\n\"profiles\":{{\"list\":[{{\"guid\":\"{}\",\"opacity\":85,\"backgroundImage\":\"old.gif\"}},{{\"guid\":\"{}\",\"experimental.pixelShaderPath\":null}},{{\"guid\":\"other\",\"backgroundImage\":\"keep.png\"}},]}}}}",
            PROFILES[0], PROFILES[1]
        );
        let mut store = json!({});
        let mut data = text.clone();
        for image in ["reef.png", "city.png"] {
            data = patch(
                &data,
                &mut store,
                Some(&json!({(SHADER):"art.hlsl",(TEXTURE):image,"backgroundImage":""})),
            )
            .unwrap();
            assert_eq!(data.matches(image).count(), 2);
            assert!(
                data.contains("keep.png")
                    && data.contains("\"opacity\":85")
                    && data.starts_with("\u{feff}{// keep me")
            );
        }
        let restored = patch(&data, &mut store, None).unwrap();
        let parse = |s: &str| {
            CstRootNode::parse(s.trim_start_matches('\u{feff}'), &Default::default())
                .unwrap()
                .object_value()
                .unwrap()
                .to_serde_value()
                .unwrap()
        };
        assert_eq!(parse(&restored), parse(&text));
        let edited = data.replacen("art.hlsl", "manual.hlsl", 1);
        let restored = patch(&edited, &mut store, None).unwrap();
        assert!(
            restored.contains("manual.hlsl")
                && restored.contains("old.gif")
                && !restored.contains("city.png")
        );
    }
}
