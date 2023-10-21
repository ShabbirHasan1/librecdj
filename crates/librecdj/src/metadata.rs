use id3::{Frame, Tag, TagLike, Version};
use std::io::Write;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use tracing::error;

#[derive(Default, Debug, Clone)]
pub struct Metadata {
    pub artist: String,
    pub title: String,
    pub bpm: f32,
    pub key: String,
    pub comment: String,
    pub mood: String,
}

impl Metadata {
    fn serialize(&self) -> String {
        format!(
            "artist: {}\ntitle: {}\nbpm: {}\nkey: {}\nmood: {}\ncomment: {}",
            self.artist, self.title, self.bpm, self.key, self.mood, self.comment
        )
    }

    fn deserialize(deserialize: &str) -> Result<Self, String> {
        let mut artist: String = "".into();
        let mut title: String = "".into();
        let mut bpm: f32 = -1.0;
        let mut key: String = "".into();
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
                "key" => key = v.into(),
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

pub fn read_metadata(file_path: &str) -> Option<Metadata> {
    let src = std::fs::File::open(file_path).expect("failed to open media");

    // Create the media source stream.
    let mss = MediaSourceStream::new(Box::new(src), Default::default());

    // Create a probe hint using the file's extension. [Optional]
    let mut hint = Hint::new();
    hint.with_extension("mp3");

    // Use the default options for metadata and format readers.
    let meta_opts: MetadataOptions = Default::default();
    let fmt_opts: FormatOptions = Default::default();

    // Probe the media source.
    let mut probed = match symphonia::default::get_probe().format(&hint, mss, &fmt_opts, &meta_opts)
    {
        Ok(probed) => probed,
        Err(_) => {
            error!("Unsupported format");
            return None;
        }
    };

    let mut metadata = Metadata::default();
    if let Some(metadata_rev) = probed.metadata.get().as_ref().and_then(|m| m.current()) {
        for tag in metadata_rev.tags() {
            if tag.key == "TPE1" {
                metadata.artist = tag.value.to_string();
            } else if tag.key == "TIT2" {
                metadata.title = tag.value.to_string();
            } else if tag.key == "TBPM" {
                metadata.bpm = tag.value.to_string().parse().unwrap_or(0.0);
            } else if tag.key == "TKEY" {
                let key_string = tag.value.to_string();
                metadata.key = match libkeynotation::KeyNotation::try_from_string(&key_string) {
                    Ok(key_notation) => key_notation.into_lancelot().to_string(),
                    Err(_) => key_string,
                };
            } else if tag.key == "TMOO" {
                metadata.mood = tag.value.to_string();
            } else if tag.key == "COMM!eng" {
                metadata.comment = tag.value.to_string();
            }
        }
    } else {
        return None;
    }

    Some(metadata)
}

pub fn write_metadata(file_path: &str, metadata: &Metadata) -> Result<(), String> {
    let mut tag = match Tag::read_from_path(file_path) {
        Ok(tag) => tag,
        Err(err) => return Err(err.to_string()),
    };
    tag.set_artist(&metadata.artist);
    tag.set_title(&metadata.title);

    tag.add_frame(Frame::text("TBPM", metadata.bpm.to_string()));
    tag.add_frame(Frame::text("TKEY", &metadata.key));
    tag.add_frame(Frame::text("TMOO", &metadata.mood));
    tag.add_frame(id3::frame::Comment {
        lang: "eng".into(),
        description: "".into(),
        text: metadata.comment.clone(),
    });

    tag.write_to_path(file_path, Version::Id3v24)
        .map_err(|_| "Failed writing tags".to_string())
}

pub fn edit_metadata_with_editor(file_path: &str) {
    let metadata = read_metadata(file_path).unwrap_or_default();

    // serialize metadata
    let metadata_serialized = metadata.serialize();

    // create temp file

    let mut tempfile = tempfile::Builder::new()
        .prefix("my-temporary-note")
        .suffix(".txt")
        .rand_bytes(5)
        .tempfile()
        .expect("Failed creating temp file");

    tempfile
        .write_all(metadata_serialized.as_bytes())
        .expect("Failed writing to tempfile");

    let tempfile_path = tempfile
        .path()
        .to_str()
        .expect("Failed creating tempfile path str");

    crate::open_editor("nvim", &[tempfile_path]);
    let tempfile_string =
        std::fs::read_to_string(tempfile_path).expect("Failed reading from tempfile");

    match Metadata::deserialize(&tempfile_string) {
        Ok(metadata) => write_metadata(file_path, &metadata).expect("Failed writing metadata"),
        Err(err) => error!("Failed deserializing metadata from tempfile: {}", err),
    }
}
