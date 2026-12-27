//! Choices worn over a built-in look, and the portable files the editor reads.
pub mod activity;
pub mod css;
pub mod desktop;
pub mod host;
pub mod launch;
pub mod log;
pub mod profile;
pub mod review;
pub mod usage;
pub mod memory;
pub(crate) mod meter;
use crate::json::Json;
use crate::text::units;
use crate::{calls, json, wire};

wire! {
    pub struct LookColours {
        pub name:String, pub dark:bool, pub paper:u32, pub surface:u32, pub ink:u32, pub accent:u32, pub font:Option<String>,
    }
    pub struct LookImport {
        pub colours:Option<LookColours>,pub problem:Option<String>,pub css:Option<String>,pub unknown_font:bool,pub clipped:bool,
    }
    pub struct LookChoice {
        pub built_in:String,pub default_look:String,pub custom:String,pub bubble:String,pub before:String,
    }
    pub struct LookChange { pub key:String,pub value:String,pub quiet:bool }
    pub struct LookPreset { pub name:String,pub family:String,pub keyboard:String,pub forced:Option<String>,pub direct:bool }
}

fn preset(name: &str) -> LookPreset {
    let (name, keyboard, forced, direct) = match name {
        "porcelain" | "poolTile" => (name, "blue", Some("light"), true),
        "surroundings" | "orbit" => (name, "silver", Some("dark"), true),
        "blackCherry" => (name, "pink", Some("dark"), true),
        "rose" => (name, "pink", Some("light"), true),
        "mist" => (name, "ghost", Some("light"), false),
        "lamplight" => (name, "orange", Some("dark"), false),
        "sharp" => (name, "ghost", None, false),
        _ => ("ghost", "white", None, true),
    };
    let family = if matches!(name, "mist" | "lamplight") { "ghost" } else { name };
    LookPreset { name: name.into(), family: family.into(), keyboard: keyboard.into(), forced: forced.map(String::from), direct }
}

fn change(key: &str, value: &str, quiet: bool) -> LookChange {
    LookChange { key: key.into(), value: value.into(), quiet }
}

fn pack(look: &LookPreset) -> LookChange {
    change(&format!("look_pack_{}", look.family), if look.family == look.name { "" } else { &look.name }, true)
}

fn read(text: &str) -> Result<LookImport, &'static str> {
    let raw = Json::read(text).ok_or("file")?;
    if raw.get("ghostlook").and_then(Json::int).ok_or("file")? > 1 {
        return Err("newer");
    }
    let fields = raw.get("colours").and_then(Json::map).ok_or("missing")?;
    let name = units::trim(raw.get_str("name").ok_or("missing")?);
    let dark = raw.get("dark").and_then(Json::bool).ok_or("missing")?;
    let rgb = |key: &str| {
        let digits = fields.get(key).and_then(Json::str).and_then(|s| s.strip_prefix('#')).ok_or("colour")?;
        if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("colour");
        }
        Ok(0xff000000 | u32::from_str_radix(digits, 16).map_err(|_| "colour")?)
    };
    let font = raw.get_str("font").filter(|s| !s.is_empty());
    let face = font.filter(|s| matches!(*s, "arimo" | "readable" | "mono"));
    let colours = LookColours {
        name: name.into(),
        dark,
        paper: rgb("background")?,
        surface: rgb("surface")?,
        ink: rgb("text")?,
        accent: rgb("accent")?,
        font: face.map(String::from),
    };
    if name.chars().any(|c| c.is_ascii_control()) {
        return Err("control");
    }
    if name.is_empty() {
        return Err("name");
    }
    if name.len() > 40 {
        return Err("long");
    }
    let css = raw.get_str("css").filter(|s| !units::trim(s).is_empty());
    Ok(LookImport {
        colours: Some(colours),
        problem: None,
        css: css.map(css::look_css_text),
        unknown_font: font != face,
        clipped: css.is_some_and(|s| units::length(s) > css::LIMIT),
    })
}

calls! {
    now {
        /// The presets in picker order, including each family's textures.
        pub fn look_presets()->Vec<LookPreset> {
            ["ghost","porcelain","surroundings","poolTile","blackCherry","rose","orbit","mist","lamplight","sharp"].map(preset).into()
        }
        /// Changes in the order in which the keyboard and the screens should see them.
        pub fn look_choose(state:LookChoice,action:&str,value:&str)->Vec<LookChange> {
            let old=preset(if state.built_in.is_empty(){&state.default_look}else{&state.built_in});
            let bubble=if state.bubble.is_empty() {if old.name=="orbit" {"theme"} else {"white"}} else {state.bubble.as_str()};
            let mut out=Vec::new();
            match action {
                "settle" if matches!(state.built_in.as_str(),"phosphor"|"dialup"|"runestone")=>{
                    out.push(change("theme_bubble","white",false));
                    out.push(change("look","ghost",false));
                    if bubble=="theme" && state.custom.is_empty() {out.push(change("bubble",&state.before,false));}
                }
                "preset"=>{
                    let new=preset(value);
                    if old.name==new.name {
                        if state.built_in.is_empty(){out.push(change("look",&new.name,true));}
                        return out;
                    }
                    if old.name=="ghost" && bubble!="theme" {out.push(change("bubble_before_look",bubble,false));}
                    out.extend([pack(&old),pack(&new),change("theme_bubble",&new.keyboard,false),change("look",&new.name,false)]);
                    if new.name!="ghost" && state.bubble!="theme" {out.push(change("bubble","theme",false));}
                    else if new.name=="ghost" && state.bubble=="theme" {out.push(change("bubble",&state.before,false));}
                }
                _=>{}
            }
            out
        }
        /// Read a .uplinklook or an older .ghostlook. Colours still pass through the theme's contrast check.
        pub fn look_import(text:&str)->LookImport {
            read(text).unwrap_or_else(|why|LookImport{colours:None,problem:Some(why.into()),css:None,unknown_font:false,clipped:false})
        }
        /// The fields in file order, for the host's indented JSON writer.
        pub fn look_export(theme:LookColours,css:Option<&str>)->String {
            let hex=|v:u32|format!("#{:06X}",v & 0xffffff);
            let colours=json!({"background":hex(theme.paper),"surface":hex(theme.surface),"text":hex(theme.ink),"accent":hex(theme.accent)});
            json!({"ghostlook":1,"name":units::trim(&theme.name),"dark":theme.dark,"colours":colours}).and("font",theme.font)
                .and("css",css.filter(|s|!units::trim(s).is_empty()).map(css::look_css_text)).to_string()
        }
        /// A suggested file name, without directories or control characters.
        pub fn look_filename(name:&str)->String {
            let safe:String=name.chars().filter(|c|c.is_ascii_alphanumeric()||matches!(c,' '|'_'|'-')).collect();
            let plain=safe.split_whitespace().collect::<Vec<_>>().join(" ");
            format!("{}.uplinklook",if plain.is_empty() {"My look"} else {&plain})
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_files_keep_their_colours_and_skip_an_unknown_font() {
        let raw = r##"{"ghostlook":1,"name":" Night ","dark":true,"colours":{"background":"#070809","surface":"#222222","text":"#eeeeee","accent":"#12CD56"},"font":"later"}"##;
        let file = look_import(raw);
        assert!(file.unknown_font);
        let theme = file.colours.unwrap();
        assert_eq!(theme.name, "Night");
        assert_eq!(theme.paper, 0xff070809);
        assert_eq!(look_import(&look_export(theme.clone(), None)).colours, Some(theme));
        assert_eq!(look_import(&raw.replace("#070809", "#+70809")).problem.as_deref(), Some("colour"));
    }
    #[test]
    fn the_keyboard_gets_the_colour_before_the_look() {
        let state = LookChoice {
            built_in: "ghost".into(),
            default_look: "orbit".into(),
            custom: String::new(),
            bubble: "pink".into(),
            before: "blue".into(),
        };
        let got = look_choose(state, "preset", "lamplight");
        assert_eq!(got[0], change("bubble_before_look", "pink", false));
        assert_eq!(got[2], change("look_pack_ghost", "lamplight", true));
        assert_eq!(got[3], change("theme_bubble", "orange", false));
        assert_eq!(got[5], change("bubble", "theme", false));
    }
}
