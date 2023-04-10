use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use tracing::{debug, error};

#[derive(Default, Debug, Clone)]
pub struct Metadata {
    pub artist: String,
    pub title: String,
    pub bpm: f32,
    pub key: String,
    pub comment: String,
}

pub fn read_metadata(file_path: &str) -> Option<Metadata> {
    let src = std::fs::File::open(&file_path).expect("failed to open media");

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
                metadata.key = tag.value.to_string();
            } else if tag.key == "COMM!eng" {
                metadata.comment = tag.value.to_string();
            }
        }
    } else {
        return None;
    }

    Some(metadata)
}
