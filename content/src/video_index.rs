use std::{collections::HashMap, fs::DirEntry, path::PathBuf};

use regex::Regex;
use shared::model;
use thiserror::Error;
use tracing::info;

#[derive(Debug, Error)]
pub enum VideoIndexError {
    #[error("failed to read {}", path.display())]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("failed to parse the WebVTT in {}", path.display())]
    Parse {
        path: PathBuf,
        source: subtp::ParseError,
    },
    #[error("failed to read an event id from the name of {}", path.display())]
    EventId {
        path: PathBuf,
        source: std::num::ParseIntError,
    },
}

#[derive(Debug)]
pub struct VideoIndex {
    entries: HashMap<model::EventId, VideoIndexEntry>,
}

#[derive(Debug)]
pub struct VideoIndexEntry {
    webvtt: subtp::vtt::WebVtt,
}

impl VideoIndex {
    pub fn empty_index() -> VideoIndex {
        VideoIndex {
            entries: HashMap::new(),
        }
    }

    pub fn from_content_area(base_path: &PathBuf) -> Result<VideoIndex, VideoIndexError> {
        info!("Building index of video content in {:?} ... ", base_path);
        let mut entries: HashMap<model::EventId, VideoIndexEntry> = HashMap::new();
        let mut video_content_count = 0;
        let dir_entries = std::fs::read_dir(base_path)
            .and_then(|dir| dir.collect::<Result<Vec<DirEntry>, _>>())
            .map_err(|source| VideoIndexError::Read {
                path: base_path.clone(),
                source,
            })?;
        #[expect(clippy::unwrap_used, reason = "the pattern is a valid constant")]
        let file_regex = Regex::new(r"fosdem-2024-(?<event_id>\d+)-").unwrap();
        for entry in dir_entries {
            let file_name = entry.file_name();
            if let Some(c) = file_regex.captures(&file_name.to_string_lossy()) {
                if let Some(m) = c.name("event_id") {
                    let path = entry.path();
                    let event_in_year =
                        m.as_str()
                            .parse()
                            .map_err(|source| VideoIndexError::EventId {
                                path: path.clone(),
                                source,
                            })?;
                    let event_id = model::EventId::new(2024, event_in_year);
                    let content =
                        std::fs::read_to_string(&path).map_err(|source| VideoIndexError::Read {
                            path: path.clone(),
                            source,
                        })?;
                    let webvtt = subtp::vtt::WebVtt::parse(&content)
                        .map_err(|source| VideoIndexError::Parse { path, source })?;
                    entries.insert(event_id, VideoIndexEntry { webvtt });
                    video_content_count += 1;
                }
            }
        }
        info!("Read {} events with video content ", video_content_count);
        Ok(VideoIndex { entries })
    }

    pub fn webvtt_for_event_id(&self, event_id: model::EventId) -> Option<subtp::vtt::WebVtt> {
        self.entries
            .get(&event_id)
            .map(|entry| entry.webvtt.clone())
    }
}
