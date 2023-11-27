pub use libkeynotation::Key;
use lofty::{ItemKey, LoftyError, Probe, Tag, TagExt, TaggedFileExt};
use std::path::Path;

#[derive(Debug, Clone)]
pub enum KeyContainer {
    Parsed(Key),
    Unparsed(String),
}

impl Default for KeyContainer {
    fn default() -> Self {
        Self::Unparsed("".to_string())
    }
}

impl KeyContainer {
    pub fn from_string(s: &str) -> Self {
        match Key::from_string(s) {
            Ok(key) => Self::Parsed(key),
            Err(()) => Self::Unparsed(s.to_string()),
        }
    }
}

impl std::fmt::Display for KeyContainer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Parsed(key) => write!(f, "{}", key),
            Self::Unparsed(s) => write!(f, "{}", s),
        }
    }
}

#[derive(Default, Debug, Clone)]
pub struct Metadata {
    pub artist: String,
    pub title: String,
    pub bpm: f32,
    pub key: KeyContainer,
    pub comment: String,
    pub mood: String,
}

impl Metadata {
    pub fn serialize(&self) -> String {
        format!(
            "artist: {}\ntitle: {}\nbpm: {}\nkey: {}\nmood: {}\ncomment: {}",
            self.artist, self.title, self.bpm, self.key, self.mood, self.comment
        )
    }

    pub fn deserialize(deserialize: &str) -> Result<Self, String> {
        let mut artist: String = "".into();
        let mut title: String = "".into();
        let mut bpm: f32 = -1.0;
        let mut key = KeyContainer::default();
        let mut comment: String = "".into();
        let mut mood: String = "".into();

        for (i, line) in deserialize.split('\n').enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let (k, v) = match line.split_once(':') {
                None => return Err(format!("Line {}: Could not find seperator ':'", i + 1)),
                Some((k, v)) => (k, v),
            };
            let k = k.trim();
            let v = v.trim();
            match k {
                "artist" => artist = v.into(),
                "title" => title = v.into(),
                "bpm" => match v.parse::<f32>() {
                    Ok(v) => bpm = v,
                    Err(_) => {
                        return Err(format!("Line {}: Could not parse {} to a f32", i + 1, v))
                    }
                },
                "key" => key = KeyContainer::from_string(v.into()),
                "mood" => mood = v.into(),
                "comment" => comment = v.into(),
                _ => return Err(format!("Line: {}: Invalid key: {}", i + 1, key)),
            }
        }

        Ok(Self {
            artist,
            title,
            bpm,
            key,
            mood,
            comment,
        })
    }
}

pub fn read_metadata(path: impl AsRef<Path>) -> Result<Metadata, LoftyError> {
    let tagged_file = Probe::open(path)?.read()?;

    let tag = match tagged_file.primary_tag() {
        Some(primary_tag) => primary_tag,
        // If the "primary" tag doesn't exist, we just grab the
        // first tag we can find. Realistically, a tag reader would likely
        // iterate through the tags to find a suitable one.
        None => match tagged_file.first_tag() {
            Some(tag) => tag,
            None => return Ok(Metadata::default()),
        },
    };

    macro_rules! get_tag_string {
        (ItemKey::$key:ident) => {
            tag.get_string(&ItemKey::$key).unwrap_or("").to_string()
        };
    }

    let bpm: f32 = get_tag_string!(ItemKey::Bpm).parse::<f32>().unwrap_or(0.0);

    let key = KeyContainer::from_string(&get_tag_string!(ItemKey::InitialKey));

    let metadata = Metadata {
        artist: get_tag_string!(ItemKey::TrackArtist),
        title: get_tag_string!(ItemKey::TrackTitle),
        bpm,
        key,
        comment: get_tag_string!(ItemKey::Comment),
        mood: get_tag_string!(ItemKey::Mood),
    };
    Ok(metadata)
}
pub fn write_metadata(
    path: impl AsRef<Path> + Copy,
    metadata: &Metadata,
) -> Result<(), LoftyError> {
    let mut tagged_file = Probe::open(path)?.read()?;

    let tag = match tagged_file.primary_tag_mut() {
        Some(primary_tag) => primary_tag,
        None => {
            if let Some(first_tag) = tagged_file.first_tag_mut() {
                first_tag
            } else {
                let tag_type = tagged_file.primary_tag_type();

                eprintln!("WARN: No tags found, creating a new tag of type `{tag_type:?}`");
                tagged_file.insert_tag(Tag::new(tag_type));

                tagged_file.primary_tag_mut().unwrap()
            }
        }
    };

    tag.insert_text(ItemKey::TrackArtist, metadata.artist.clone());
    tag.insert_text(ItemKey::TrackTitle, metadata.title.clone());
    tag.insert_text(ItemKey::Bpm, metadata.bpm.to_string());
    tag.insert_text(ItemKey::InitialKey, metadata.key.to_string());
    tag.insert_text(ItemKey::Comment, metadata.comment.clone());
    tag.insert_text(ItemKey::Mood, metadata.mood.clone());
    tag.save_to_path(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let metadata = read_metadata(
"/home/kerle/Musik/Techno/2023/05-Mai-Yuna/Kenji Hina - Tokyo Rythms Trilogy - 01 Laced Up.aiff"
        )
        .expect("Failed reading metadata");

        println!("{metadata:?}")
    }
}
