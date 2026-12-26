//! A custom look is four opaque RGB colours, a name in UTF-8 and an optional face.
#![allow(dead_code)] // until the app asks it
use crate::patterns;
use crate::text::{base64, units};

patterns! { CODE = r"GT[12][A-Za-z0-9_-]{18,80}"; }

const FONTS: [&str; 3] = ["arimo", "readable", "mono"];
const NAME: usize = 40;

struct Theme {
    name: String,
    dark: bool,
    colours: [[u8; 3]; 4],
    face: u8,
}

fn lightness(rgb: [u8; 3]) -> f64 {
    let [r, g, b] = rgb.map(|channel| {
        let s = f64::from(channel) / 255.0;
        if s <= 0.03928 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    });
    r * 0.2126 + g * 0.7152 + b * 0.0722
}

fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (x, y) = (lightness(a), lightness(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

impl Theme {
    fn read(text: &str) -> Option<Self> {
        let code = &text[CODE.first(text)?];
        let bytes = base64::from_link(&code[3..])?;
        if !(14..=13 + NAME).contains(&bytes.len()) {
            return None;
        }
        let face = bytes[0] >> 1;
        if (face != 0) != code.starts_with("GT2") || usize::from(face) > FONTS.len() {
            return None;
        }
        let raw = std::str::from_utf8(&bytes[13..]).ok()?;
        if raw.chars().any(|c| c < ' ' || c == '\x7f') {
            return None;
        }
        let name = units::trim(raw);
        let colours = std::array::from_fn(|i| {
            let at = 1 + 3 * i;
            [bytes[at], bytes[at + 1], bytes[at + 2]]
        });
        let [paper, surface, ink, _] = colours;
        if name.is_empty() || contrast(ink, paper) < 3.0 || contrast(ink, surface) < 3.0 {
            return None;
        }
        Some(Self { name: name.into(), dark: bytes[0] & 1 != 0, colours, face })
    }

    fn font(&self) -> Option<&'static str> {
        Some(FONTS[usize::from(self.face.checked_sub(1)?)])
    }

    fn code(&self) -> String {
        let mark = if self.face == 0 { "GT1" } else { "GT2" };
        let mut bytes = vec![u8::from(self.dark) | self.face << 1];
        bytes.extend(self.colours.into_iter().flatten());
        bytes.extend(units::trim(&self.name).bytes().take(NAME));
        format!("{mark}{}", base64::for_link(&bytes))
    }

    fn on_accent(&self) -> [u8; 3] {
        let light = [255; 3];
        let dark = [22, 24, 29];
        let accent = self.colours[3];
        if contrast(accent, light) >= contrast(accent, dark) { light } else { dark }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::Json;

    #[test]
    fn share_codes() {
        let cases = Json::read(include_str!("../vectors/small_v1.json")).unwrap();
        for row in cases.get("looks").unwrap().list().unwrap() {
            let row = row.list().unwrap();
            let bytes = row[1].list().unwrap().iter().map(|b| b.int().unwrap() as u8).collect::<Vec<_>>();
            let code = format!("{}{}", row[0].str().unwrap(), base64::for_link(&bytes));
            let read = Theme::read(&format!("Try this ({code})."));
            assert_eq!(read.as_ref().map(|t| t.name.as_str()), row[2].str());
            assert_eq!(read.as_ref().and_then(Theme::font), row[3].str());
            if let Some(theme) = read {
                assert_eq!(theme.code(), code);
                if theme.name == "Dusk" {
                    assert_eq!(theme.on_accent(), [22, 24, 29]);
                }
            }
        }
    }
}
