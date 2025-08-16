use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Triggers(Vec<Trigger>);

#[derive(Serialize, Debug, Deserialize)]
pub struct Script {
    report: Triggers,
    summary: String,
    genres: Vec<u32>,
    season_episode: Option<(u32, u32)>,
    year: Option<u32>,
    name: String,
    kind: MediaType,
}

#[derive(Serialize, Debug, Deserialize)]
enum MediaType {
    Movie,
    Show(u32), // episode number
}

#[derive(Serialize, Debug, Deserialize)]
struct Trigger {
    trigger: String,
    context: Option<String>,
    answer: String,
    certainty: f32,
}

#[derive(Debug)]
pub struct Movie {
    pub name: String,
    pub year: u32,
    pub info: Script,
    pub poster: PathBuf,
    pub subtitles: PathBuf,
}

#[derive(Debug)]
pub struct Episode {
    pub season: String,
    pub episode_file: PathBuf,
    pub subtitles: PathBuf,
    pub info: Script,
}

#[derive(Debug)]
pub struct Show {
    pub name: String,
    pub year: u32,
    pub poster: PathBuf,
    pub episodes: Vec<Episode>,
}
