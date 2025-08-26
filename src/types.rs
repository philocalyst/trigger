use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Clone, Deserialize, Debug)]
pub struct Triggers(pub(crate) Vec<Trigger>);

#[derive(Serialize, Debug, Deserialize)]
pub struct Script {
    pub report: Triggers,
    pub summary: String,
    pub genres: Vec<u32>,
    pub season_episode: Option<(u32, u32)>,
    pub year: Option<u32>,
    pub name: String,
    pub kind: MediaType,
}

#[derive(Serialize, Debug, Deserialize)]
pub enum MediaType {
    Movie,
    Show(u32), // episode number
}

#[derive(Serialize, Clone, Debug, Deserialize)]
pub struct Trigger {
    pub trigger: String,
    pub context: Option<String>,
    pub answer: String,
    pub certainty: f32,
}

#[derive(Debug)]
pub struct Movie {
    pub name: String,
    pub year: u32,
    pub info: Script,
    pub poster: PathBuf,
    pub subtitles: PathBuf,
    pub id: String,
}

#[derive(Debug)]
pub struct Episode {
    pub season: String,
    pub episode_file: PathBuf,
    pub subtitles: PathBuf,
    pub id: String,
    pub info: Script,
}

#[derive(Debug)]
pub struct Show {
    pub name: String,
    pub year: u32,
    pub poster: PathBuf,
    pub episodes: Vec<Episode>,
}
