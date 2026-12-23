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
use xemode::THEMES;
type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;
const XEMODE: &str = "{2301c62e-1297-4b6c-bb3b-991d088f9138}";
const PROFILES: [&str; 3] = [
    "{61c54bbd-c2c6-5271-96e7-009a87ff44bf}",
    "{0caa0dad-35be-5f56-a8ff-afceeeaa6101}",
    XEMODE,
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

fn edit_profiles(text: &str, edit: impl FnOnce(&CstObject) -> Result<()>) -> Result<String> {
    let bom = text.starts_with('\u{feff}');
    let root = CstRootNode::parse(
        text.trim_start_matches('\u{feff}'),
        &ParseOptions::default(),
    )?;
    let profiles = root
        .object_value()
        .and_then(|o| o.object_value("profiles"))
        .ok_or("Missing profiles")?;
    edit(&profiles)?;
    let mut data = root.to_string();
    if bom {
        data.insert(0, '\u{feff}');
    }
    Ok(data)
}

fn is_profile(profile: &CstObject, guid: &str) -> bool {
    property(profile, "guid")
        .is_some_and(|s| s.as_str().is_some_and(|v| v.eq_ignore_ascii_case(guid)))
}

// Read the actual profile, not the last preview or a separate counter. The
// fragment supplies Reef before the first override; Off writes empty strings.
fn current_theme(
    profiles: &CstObject,
    guid: &str,
    managed: Option<&Value>,
) -> Result<Option<usize>> {
    let list = profiles
        .array_value("list")
        .ok_or("Missing profiles.list in Terminal settings")?;
    let profile = list
        .elements()
        .into_iter()
        .filter_map(|n| n.as_object())
        .find(|p| is_profile(p, guid));
    let texture = profile.as_ref().and_then(|p| property(p, TEXTURE));
    let shader = profile.as_ref().and_then(|p| property(p, SHADER));
    if let Some(state) = managed {
        // Performance toggles are not a request to replace a manual edit, even
        // when the other shader happens to be named xemode.hlsl as well.
        let last = &state[guid]["last"];
        let background = profile
            .as_ref()
            .and_then(|p| property(p, "backgroundImage"));
        if texture.as_ref() != last.get(TEXTURE)
            || shader.as_ref() != last.get(SHADER)
            || background
                .as_ref()
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty())
        {
            return Ok(None);
        }
    }
    let current = match (&texture, &shader) {
        (None, None) if guid.eq_ignore_ascii_case(XEMODE) => Some("reef"),
        (Some(Value::String(path)), Some(Value::String(effect)))
            if matches!(
                Path::new(effect).file_name().and_then(|s| s.to_str()),
                Some("xemode.hlsl" | "reef.hlsl")
            ) =>
        {
            Path::new(path).file_stem().and_then(|stem| stem.to_str())
        }
        _ => None,
    };
    Ok(THEMES.iter().position(|s| Some(s.id) == current))
}

fn next_theme(profiles: &CstObject, guid: &str) -> Result<&'static str> {
    let current = current_theme(profiles, guid, None)?;
    Ok(THEMES[current.map_or(0, |i| (i + 1) % THEMES.len())].id)
}

// The saved map is sparse: the absence of a property differs from JSON null.
fn update_profiles(
    profiles: &CstObject,
    state: &mut Value,
    art: Option<&Value>,
    targets: &[&str],
) -> Result<()> {
    let opacity = profiles
        .object_value("defaults")
        .and_then(|o| property(&o, "opacity"));
    let list = profiles
        .array_value("list")
        .ok_or("Missing profiles.list in Terminal settings")?;
    let entries = list.elements();
    for &guid in targets {
        let existing = entries
            .iter()
            .filter_map(|n| n.as_object())
            .find(|p| is_profile(p, guid));
        // Fragment profiles may not have an override in settings.json until
        // Terminal saves settings for the first time.
        let added = existing.is_none();
        let profile = match existing {
            Some(p) => p,
            None if guid == XEMODE && art.is_some() => {
                // The CST macro uses the in-scope json! for nested values.
                use jsonc_parser::json;
                list.append(json!({"guid": XEMODE, "source":"BaryuH.Xemode"}))
                    .as_object()
                    .ok_or("Could not create the Xemode profile override")?
            }
            None => continue,
        };
        let saved = &mut state[guid];
        if saved.is_null() {
            *saved = json!({"original":{},"last":{},"added":added});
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
                .unwrap_or(if guid == XEMODE { 85 } else { 100 })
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
        } else if saved["added"] == true
            && profile.to_serde_value() == Some(json!({"guid":XEMODE,"source":"BaryuH.Xemode"}))
        {
            profile.remove();
        }
    }
    Ok(())
}
fn replace(path: &Path, data: &[u8], expected: Option<&[u8]>) -> Result<()> {
    let temp = path.with_extension(format!("xemode-{}.tmp", std::process::id()));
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
enum Action<'a> {
    Apply(&'a str),
    Performance { eco: bool },
    Next,
    Off,
    Restore,
}

fn change(home: &Path, action: Action<'_>) -> Result<()> {
    let backup = home.join("restore.json");
    let restoring = matches!(action, Action::Restore);
    let marker = home.join(xemode::ECO_MARKER);
    let was_eco = marker.try_exists()?;
    let mut state: Value = if backup.try_exists()? {
        serde_json::from_slice(&fs::read(&backup)?)?
    } else if restoring {
        if was_eco {
            fs::remove_file(marker)?;
        }
        return Ok(());
    } else {
        json!({})
    };
    let path = settings()?;
    let original = fs::read_to_string(&path)?;
    let mut selected = None;
    let data = edit_profiles(&original, |profiles| {
        let art = match action {
            Action::Apply(id) => Some(artwork(home, id, was_eco)?),
            Action::Next => {
                let guid = env::var("WT_PROFILE_ID").unwrap_or_default();
                let profile = PROFILES
                    .into_iter()
                    .find(|p| guid.eq_ignore_ascii_case(p))
                    .unwrap_or(XEMODE);
                let id = next_theme(profiles, profile)?;
                selected = Some(id);
                Some(artwork(home, id, was_eco)?)
            }
            Action::Performance { eco } => {
                // A fresh installation has Reef only in Xemode. Changing the
                // performance preference must not enable art in unrelated tabs.
                for guid in PROFILES {
                    if !eco && state.get(guid).is_none() {
                        continue;
                    }
                    if let Some(index) = current_theme(profiles, guid, Some(&state))? {
                        let target = artwork(home, THEMES[index].id, eco)?;
                        update_profiles(profiles, &mut state, Some(&target), &[guid])?;
                    }
                }
                return Ok(());
            }
            Action::Off => Some(json!({(SHADER):"",(TEXTURE):"","backgroundImage":""})),
            Action::Restore => None,
        };
        update_profiles(profiles, &mut state, art.as_ref(), &PROFILES)
    })?;
    if data != original {
        if !restoring {
            replace(&backup, &serde_json::to_vec_pretty(&state)?, None)?;
        }
        replace(&path, data.as_bytes(), Some(original.as_bytes()))?;
    }
    if restoring {
        fs::remove_file(backup)?;
    }
    if was_eco && matches!(action, Action::Performance { eco: false } | Action::Restore) {
        fs::remove_file(&marker)?;
    }
    if let Action::Performance { eco } = action {
        if eco {
            if !was_eco {
                replace(&marker, b"", None)?;
            }
            println!("Eco: compact backgrounds, 15 FPS previews.");
        } else {
            println!("Quality: full resolution, 30 FPS previews.");
        }
    } else if let Some(id) = selected {
        println!("Background: {id}");
    } else {
        println!("Background updated. You can keep typing in this tab.");
    }
    Ok(())
}
fn artwork(home: &Path, id: &str, eco: bool) -> Result<Value> {
    if !THEMES.iter().any(|s| s.id == id) {
        return Err("Unknown theme. Use xemode --list.".into());
    }
    // Reef has its own continuous, independently scrolling layers. Other
    // scenes use the moving cell atlas baked by xemode-wallpaper.
    let (shader, texture) = if id == "reef" {
        (
            home.join("reef.hlsl"),
            home.join(if eco { r"eco\reef.png" } else { "reef.png" }),
        )
    } else {
        let version = if eco {
            concat!(env!("CARGO_PKG_VERSION"), "-eco")
        } else {
            VERSION
        };
        let dir = home.join("cache").join(version);
        fs::create_dir_all(&dir)?;
        (home.join("xemode.hlsl"), dir.join(format!("{id}.png")))
    };
    if !shader.is_file() || (id == "reef" && !texture.is_file()) {
        return Err("Missing background files. Run setup again.".into());
    }
    if !texture.is_file() {
        println!("Drawing {id} for the first time...");
        let mut cmd = Command::new(home.join("xemode-wallpaper.exe"));
        if eco {
            cmd.arg("--eco");
        }
        let status = cmd.arg(id).arg(&texture).status()?;
        if !status.success() {
            return Err("Could not draw the background".into());
        }
    }
    Ok(json!({(SHADER):shader,(TEXTURE):texture,"backgroundImage":""}))
}
fn clean(home: &Path) -> Result<()> {
    let root = home.join("cache");
    if !root.try_exists()? {
        return Ok(());
    }
    for entry in fs::read_dir(&root)? {
        let dir = entry?;
        let name = dir.file_name();
        let name = name.to_string_lossy();
        let version = name.strip_suffix("-eco").unwrap_or(&name);
        if !dir.file_type()?.is_dir()
            || version.is_empty()
            || !version.chars().all(|c| c.is_ascii_digit() || c == '.')
        {
            continue;
        }
        for theme in THEMES {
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
        .open(home.join("xemode.lock"))?;
    guard
        .try_lock()
        .map_err(|_| "Another settings change is in progress")?;
    match (args.next().as_deref(), args.next(), args.next()) {
        (Some("apply"), Some(id), None) => change(home, Action::Apply(&id)),
        (Some("next"), None, None) => change(home, Action::Next),
        (Some("eco"), None, None) => change(home, Action::Performance { eco: true }),
        (Some("quality"), None, None) => change(home, Action::Performance { eco: false }),
        (Some("off"), None, None) => change(home, Action::Off),
        (Some("restore"), None, None) => change(home, Action::Restore),
        (Some("uninstall"), None, None) => {
            change(home, Action::Restore)?;
            clean(home)
        }
        _ => Err("Expected apply <id>, next, eco, quality, off, restore or uninstall".into()),
    }
}
fn main() -> io::Result<()> {
    run().map_err(|e| io::Error::other(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn patch(text: &str, state: &mut Value, art: Option<&Value>) -> Result<String> {
        edit_profiles(text, |profiles| {
            update_profiles(profiles, state, art, &PROFILES)
        })
    }

    #[test]
    fn next_follows_the_active_profile_and_wraps() {
        let settings = json!({"profiles":{"list":[
            {"guid":PROFILES[0],(TEXTURE):r"cache\1.2.0\cosmic_hourglass.png",(SHADER):"xemode.hlsl"},
            {"guid":PROFILES[1],(TEXTURE):"",(SHADER):""}
        ]}});
        edit_profiles(&settings.to_string(), |profiles| {
            assert_eq!(next_theme(profiles, XEMODE)?, "code_rain");
            assert_eq!(next_theme(profiles, PROFILES[0])?, "reef");
            assert_eq!(next_theme(profiles, PROFILES[1])?, "reef");
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn switching_performance_skips_off_and_manually_replaced_art() {
        let image = r"cache\1.5.0-eco\sunset.png";
        let user = PROFILES[0];
        let settings = json!({"profiles":{"list":[
            {"guid":user,(TEXTURE):image,(SHADER):r"custom\xemode.hlsl"},
            {"guid":PROFILES[1],(TEXTURE):"",(SHADER):""}
        ]}});
        let state = json!({(user):{"last":{(TEXTURE):image,(SHADER):"xemode.hlsl"}}});
        edit_profiles(&settings.to_string(), |profiles| {
            assert_eq!(current_theme(profiles, user, Some(&state))?, None);
            assert_eq!(current_theme(profiles, PROFILES[1], None)?, None);
            assert_eq!(
                THEMES[current_theme(profiles, XEMODE, Some(&state))?.unwrap()].id,
                "reef"
            );
            assert_eq!(next_theme(profiles, user)?, "blossom");
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn xemode_shell_keeps_native_opacity_and_user_settings() {
        let initial = json!({"profiles":{"list":[{"guid":XEMODE,"source":"BaryuH.Xemode","opacity":85,"useAcrylic":false,"backgroundImage":null}]}});
        let mut store = json!({});
        let mut text = initial.to_string();
        for (shader, texture) in [
            ("reef.hlsl", "reef.png"),
            ("xemode.hlsl", "sky.png"),
            ("", ""),
        ] {
            text = patch(
                &text,
                &mut store,
                Some(&json!({(SHADER):shader,(TEXTURE):texture,"backgroundImage":""})),
            )
            .unwrap();
            let config: Value = serde_json::from_str(&text).unwrap();
            let profile = &config["profiles"]["list"][0];
            assert_eq!(profile[SHADER], shader);
            assert_eq!(profile[TEXTURE], texture);
            assert_eq!(profile["opacity"], 85);
            assert_eq!(profile["useAcrylic"], false);
        }
        assert_eq!(
            serde_json::from_str::<Value>(&patch(&text, &mut store, None).unwrap()).unwrap(),
            initial
        );
    }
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
            let doc = CstRootNode::parse(data.trim_start_matches('\u{feff}'), &Default::default())
                .unwrap()
                .object_value()
                .unwrap()
                .to_serde_value()
                .unwrap();
            for id in PROFILES {
                let profile = doc["profiles"]["list"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["guid"] == id)
                    .unwrap();
                assert_eq!(profile[TEXTURE], image);
            }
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
