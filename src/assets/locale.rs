//! Host text only. Keys and user translations are UTF-8. Gold's original
//! text arrays already contain font indices and stay byte-exact.
use super::{invalid, Edition, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    De,
    En,
}

impl Language {
    pub fn installed(root: &Path) -> Self {
        if root.join("DATA/TXT/ONGAME.ENG").is_file() && !root.join("DATA/TXT/ONGAME.GER").is_file()
        {
            Self::En
        } else {
            Self::De
        }
    }
    pub fn other(self) -> Self {
        match self {
            Self::De => Self::En,
            Self::En => Self::De,
        }
    }
    pub fn name(self) -> &'static [u8] {
        match self {
            Self::De => b"Deutsch",
            Self::En => b"English",
        }
    }
    pub(crate) fn ext(self) -> &'static str {
        match self {
            Self::De => "GER",
            Self::En => "ENG",
        }
    }
    pub(crate) fn source(self, root: &Path) -> PathBuf {
        if Self::installed(root) == self {
            return root.into();
        }
        let (var, folder) = match self {
            Self::De => ("S2_DATA_DE", "siedler2"),
            Self::En => ("S2_DATA_EN", "settlers2"),
        };
        let candidate = std::env::var_os(var)
            .map(PathBuf::from)
            .or_else(|| root.parent().map(|p| p.join(folder)));
        if let Some(p) =
            candidate.filter(|p| Self::installed(p) == self && Edition::detect(p).is_ok())
        {
            return p;
        }
        eprintln!(
            "{} original resources unavailable, keeping installed Gold text",
            self.ext()
        );
        root.into()
    }
    fn defaults(self) -> &'static str {
        match self {
            Self::De => include_str!("../../locales/de.toml"),
            Self::En => include_str!("../../locales/en.toml"),
        }
    }
}

// Printable subset in font09/11/14. CP437 byte F8 is used for the
// publisher mark in Gold. Invalid positions never lose a character.
pub(crate) fn code(ch: char) -> Option<u8> {
    match ch {
        '[' | ']' | '_' | '\u{60}' | '{' | '|' | '}' | '~' => None,
        ' '..='~' => Some(ch as u8),
        'ß' => Some(225),
        _ => "Çüéâäà çêëèïîìÄ    ôöòûù ÖÜ     áíóúñ"
            .chars()
            .position(|v| v == ch)
            .map(|p| 128 + p as u8),
    }
}

pub(crate) fn decode(raw: &[u8]) -> String {
    raw.iter()
        .take_while(|&&b| b != 0)
        .map(|&b| match b {
            32..=126 => char::from(b),
            225 => 'ß',
            128..=164 => "Çüéâäà çêëèïîìÄ    ôöòûù ÖÜ     áíóúñ"
                .chars()
                .nth((b - 128) as usize)
                .unwrap_or(' '),
            _ => ' ',
        })
        .collect::<String>()
        .trim()
        .to_owned()
}

type Strings = BTreeMap<String, String>;
fn slots(s: &str) -> Result<Vec<&str>> {
    let mut names = Vec::new();
    let mut rest = s;
    while let Some((before, tail)) = rest.split_once('{') {
        if before.contains('}') {
            return Err(invalid("unexpected }"));
        }
        let (key, next) = tail.split_once('}').ok_or_else(|| invalid("missing }"))?;
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') {
            return Err(invalid("invalid placeholder"));
        }
        names.push(key);
        rest = next;
    }
    if rest.contains('}') {
        return Err(invalid("unexpected }"));
    }
    names.sort_unstable();
    Ok(names)
}
fn parse(input: &str) -> Result<Strings> {
    let strings: Strings = toml::from_str(input).map_err(|e| invalid(format!("catalog: {e}")))?;
    for (key, s) in &strings {
        slots(s)?;
        if s.trim().is_empty() || s.len() > 512 {
            return Err(invalid(format!("{key}: invalid length")));
        }
        let literals = s.split('}').map(|part| part.split('{').next().unwrap());
        if let Some(ch) = literals.flat_map(str::chars).find(|&c| code(c).is_none()) {
            return Err(invalid(format!("{key}: unsupported Gold character {ch:?}")));
        }
    }
    Ok(strings)
}
fn compare(base: &Strings, other: &Strings) -> Result<()> {
    if base.keys().ne(other.keys()) {
        return Err(invalid(format!(
            "different translation keys: {:?}",
            base.keys()
                .chain(other.keys())
                .filter(|k| !base.contains_key(*k) || !other.contains_key(*k))
                .collect::<Vec<_>>()
        )));
    }
    for (key, value) in base {
        if slots(value)? != slots(&other[key])? {
            return Err(invalid(format!("{key}: mismatched placeholders")));
        }
    }
    Ok(())
}

struct Translation {
    utf8: String,
    glyphs: Vec<u8>,
}
pub(crate) struct Catalog {
    entries: BTreeMap<String, Translation>,
}
impl Catalog {
    pub fn load(language: Language) -> Result<Self> {
        let mut strings = parse(language.defaults())?;
        if let Some(dir) = std::env::var_os("S2_LOCALES") {
            let path = PathBuf::from(dir).join(if language == Language::De {
                "de.toml"
            } else {
                "en.toml"
            });
            let load = || {
                let data = super::read(&path)?;
                let candidate =
                    parse(std::str::from_utf8(&data).map_err(|_| invalid("expected UTF-8"))?)?;
                compare(&strings, &candidate)?;
                Ok::<_, std::io::Error>(candidate)
            };
            match load() {
                Ok(candidate) => strings = candidate,
                Err(e) => eprintln!("{}: {e}, using built-in translations", path.display()),
            }
        }
        Ok(Self::compile(strings))
    }
    fn compile(strings: Strings) -> Self {
        let entries = strings
            .into_iter()
            .map(|(key, utf8)| {
                let glyphs = utf8.chars().map(|c| code(c).unwrap_or(c as u8)).collect();
                (key, Translation { utf8, glyphs })
            })
            .collect();
        Self { entries }
    }
    fn entry(&self, key: &str) -> Option<&Translation> {
        self.entries.get(key).or_else(|| {
            eprintln!("missing translation: {key}");
            None
        })
    }
    pub fn get(&self, key: &str) -> &[u8] {
        self.entry(key).map_or(b"?", |t| &t.glyphs)
    }
    pub fn utf8(&self, key: &str) -> &str {
        self.entry(key).map_or("?", |t| &t.utf8)
    }
    pub fn format(&self, key: &str, fields: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut text = self.get(key);
        while let Some(i) = text.iter().position(|&b| b == b'{') {
            out.extend_from_slice(&text[..i]);
            text = &text[i + 1..];
            let j = text
                .iter()
                .position(|&b| b == b'}')
                .expect("validated catalog");
            let value = fields
                .iter()
                .find(|(k, _)| k.as_bytes() == &text[..j])
                .expect("catalog parameter");
            out.extend_from_slice(value.1);
            text = &text[j + 1..];
        }
        out.extend_from_slice(text);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_notices_use_unicode_and_follow_the_selected_catalog() {
        let de = Catalog::compile(parse(Language::De.defaults()).unwrap());
        let en = Catalog::compile(parse(Language::En.defaults()).unwrap());
        assert_eq!(de.utf8("host.saved"), "Gespeichert");
        assert_eq!(en.utf8("host.saved"), "Saved");
        assert_eq!(de.utf8("save.installation"), "Installation prüfen");
        assert_eq!(de.get("save.installation"), b"Installation pr\x81fen");
    }

    #[test]
    fn catalog_consistency() {
        let de = parse(Language::De.defaults()).unwrap();
        let en = parse(Language::En.defaults()).unwrap();
        compare(&de, &en).unwrap();
        // The product name is the same in both languages.
        assert_eq!(de["startup.title"], crate::DISPLAY_NAME);
        assert_eq!(en["startup.title"], crate::DISPLAY_NAME);
        for (k, v) in &de {
            if v == &en[k] {
                assert!(
                    matches!(
                        k.as_str(),
                        "ship.expedition"
                            | "startup.title"
                            | "trade.route_name"
                            | "common.standard"
                            | "browser.winterland"
                            | "browser.team"
                            | "browser.computer"
                            | "browser.normal"
                            | "browser.name"
                            | "browser.world9"
                    ),
                    "untranslated {k}"
                )
            }
        }
        for bad in [
            "x='a'\nx='b'",
            "a='🌻'",
            "x='{abc'",
            "x='{}'",
            "x='°'",
            "x='a}'",
            "x='a_b'",
        ] {
            assert!(parse(bad).is_err());
        }
        assert!(compare(&de, &Strings::new()).is_err());
        assert!(compare(&parse("a='{num}'").unwrap(), &parse("a='{size}'").unwrap()).is_err());
        for (ch, byte) in "äöüÄÖÜßéáñ"
            .chars()
            .zip([132, 148, 129, 142, 153, 154, 225, 130, 160, 164])
        {
            assert_eq!(code(ch), Some(byte))
        }
    }
}
