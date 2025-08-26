#![recursion_limit = "512"]
use chrono::{DateTime, Utc};
use eyre::{Context, Result};
use serde::Deserialize;
use std::fs::{self, write};
use std::path::{Path, PathBuf};

use redb::{Database, Error, ReadableTable, Table, TableDefinition};

use crate::gradiant::{gradient_from_image, render_gradient};
use crate::html::generate_main_page;
use crate::types::{Episode, Movie, Script, Show, Triggers};

mod gradiant;
mod html;
mod types;
mod typesandimpls;

const MEDIA_DIRECTORY: &str = "../Media";

pub fn list_direct_files(dir_path: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();

    // Read the directory entries
    for entry in std::fs::read_dir(dir_path)? {
        let entry = entry?; // Propagate any errors from reading an entry

        let path = entry.path(); // Get the full path of the entry

        files.push(path);
    }

    Ok(files)
}

/// Find all movies in the Movies directory
fn find_movies(movies_dir: &Path) -> Result<Vec<Movie>> {
    let mut movies = Vec::new();

    for entry in fs::read_dir(movies_dir)? {
        let entry = entry?;
        let movie_name = entry.file_name().to_string_lossy().to_string();
        let movie_path = entry.path();

        if movie_path.is_dir() {
            // Each movie has a year subdir
            for year_entry in fs::read_dir(&movie_path)? {
                let year_entry = year_entry?;
                let year_path = year_entry.path();
                println!("{year_path:?}");

                if year_path.is_dir() {
                    let year: u32 = year_entry
                        .file_name()
                        .to_string_lossy()
                        .parse()
                        .unwrap_or(0);

                    let info_path = year_path.join("info.toml");
                    let poster_path = year_path.join("poster.png");
                    let subs_path = year_path.join("main.srt");

                    let info_str = fs::read_to_string(&info_path)?;
                    let info: Script = toml::from_str(&info_str)?;

                    let movie_hash = create_identifier_movie(year, &movie_name)
                        .to_hex()
                        .to_string();

                    movies.push(Movie {
                        name: movie_name.clone(),
                        year,
                        id: movie_hash,
                        info,
                        poster: poster_path,
                        subtitles: subs_path,
                    });
                }
            }
        }
    }

    Ok(movies)
}

/// Find all TV shows in the Television directory
fn find_television(tv_dir: &Path) -> Result<Vec<Show>> {
    let mut shows = Vec::new();

    for entry in fs::read_dir(tv_dir)? {
        let entry = entry?;
        let show_name = entry.file_name().to_string_lossy().to_string();
        let show_path = entry.path();

        if show_path.is_dir() {
            for year_entry in fs::read_dir(&show_path)? {
                let year_entry = year_entry?;
                let year_path = year_entry.path();

                if year_path.is_dir() {
                    let year: u32 = year_entry
                        .file_name()
                        .to_string_lossy()
                        .parse()
                        .unwrap_or(0);

                    let poster_path = year_path.join("poster.png");
                    let mut episodes = Vec::new();

                    // Iterate seasons
                    for season_entry in fs::read_dir(&year_path)? {
                        let season_entry = season_entry?;
                        let season_path = season_entry.path();

                        if season_path.is_dir() {
                            let season_name =
                                season_entry.file_name().to_string_lossy().to_string();

                            // Iterate episodes
                            for ep_entry in fs::read_dir(&season_path)? {
                                let ep_entry = ep_entry?;
                                let ep_path = ep_entry.path();

                                if ep_path.extension().map(|e| e == "toml").unwrap_or(false) {
                                    let info_str = fs::read_to_string(&ep_path)?;
                                    let info: Script = toml::from_str(&info_str)?;

                                    let srt_path = ep_path.with_extension("srt");

                                    let episode_hash = create_identifier_show(
                                        &show_name,
                                        year,
                                        info.season_episode.unwrap(),
                                    )
                                    .to_hex()
                                    .to_string();

                                    episodes.push(Episode {
                                        id: episode_hash,
                                        season: season_name.clone(),
                                        episode_file: ep_path.clone(),
                                        subtitles: srt_path,
                                        info,
                                    });
                                }
                            }
                        }
                    }

                    shows.push(Show {
                        name: show_name.clone(),
                        year,
                        poster: poster_path,
                        episodes,
                    });
                }
            }
        }
    }

    Ok(shows)
}

use blake3::{self, Hash};

fn create_identifier_movie(movie_year: u32, movie_name: &str) -> Hash {
    let components = format!("{}{}", movie_year, movie_name);

    let hash_input = components.as_bytes();

    blake3::hash(hash_input)
}

fn create_identifier_show(name: &str, year: u32, episode_code: (u32, u32)) -> Hash {
    let components = format!("{}{}{}{}", name, year, episode_code.0, episode_code.1);

    let hash_input = components.as_bytes();

    blake3::hash(hash_input)
}

fn fill_table_with_questions(
    mut table: Table<'_, &str, (u64, u64)>,
    triggers: &Triggers,
) -> Result<()> {
    for trigger in &triggers.0 {
        table.insert(trigger.trigger.as_str(), (0, 0))?;
    }

    Ok(())
}

fn main() -> Result<()> {
    let movies = find_movies(Path::new("./Movies"))?;
    let shows = find_television(Path::new("./Television"))?;

    // Create the kv store for each show and movie
    let db = Database::create("trigger.redb")?;
    let write_txn = db.begin_write()?;

    {
        // Each movie and show episode gets its own table
        // Each table contains mapping from questions to enumerated responses
        for movie in &movies {
            let entry: TableDefinition<&str, (u64, u64)> = TableDefinition::new(movie.id.as_str());
            let mut table = write_txn.open_table(entry)?;

            fill_table_with_questions(table, &movie.info.report)?;
        }
        for show in &shows {
            for episode in &show.episodes {
                let entry: TableDefinition<&str, (u64, u64)> =
                    TableDefinition::new(episode.id.as_str());
                let mut table = write_txn.open_table(entry)?;
                fill_table_with_questions(table, &episode.info.report)?;
            }
        }
    }

    write_txn.commit()?;

    let main_page = generate_main_page(&movies, &shows)?;

    let with_css = format!(
        "{}<style>{}</style>",
        main_page.to_string(),
        include_str!("/home/miles/Downloads/trigger/src/style.css")
    );

    let input_path = Path::new("/home/miles/Downloads/redone.jpg");

    write("test.html", with_css)?;

    Ok(())
}
