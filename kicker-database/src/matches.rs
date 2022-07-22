//! Database information about the matches

use std::collections::BTreeMap;
use std::fs::{create_dir, read_dir, remove_file};
use std::path::{Path, PathBuf};

use kicker_game::assessment::{MatchdayAssessment, PlayerAssessment};
use kicker_game::{Grade, Matchday, ParseMatchdayError, ParseSeasonMatchdayError, Player, Season};
use log::info;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug)]
pub struct MatchList {
    matchdays: BTreeMap<Matchday, MatchdayAssessment>,
    directory: PathBuf,
}

impl MatchList {
    /// Create a new MatchList
    pub fn new(path: PathBuf) -> Result<MatchList, std::io::Error> {
        Ok(MatchList {
            matchdays: BTreeMap::new(),
            directory: path,
        })
    }

    /// Loads the matches from disk
    pub fn init<P: AsRef<Path>>(path: P) -> Result<MatchList, LoadMatchesError> {
        let mut match_list = MatchList {
            matchdays: BTreeMap::new(),
            directory: path.as_ref().to_path_buf(),
        };

        let path = path.as_ref().to_path_buf();
        if !path.exists() {
            info!("Creating matches directory {}", path.to_string_lossy());
            create_dir(&path)?;
        }

        for entry in read_dir(path)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().map(|ext| ext != "csv").unwrap_or(true) {
                return Err(InvalidFileError::InvalidFileExt(path).into());
            }

            let stem = match path.file_stem() {
                Some(stem) => stem.to_string_lossy().into_owned(),
                None => return Err(InvalidFileError::MissingFileStem(path).into()),
            };

            let matchday: Matchday = stem.parse()?;

            info!(
                "Loading matchday {} from file {}",
                matchday,
                path.to_string_lossy()
            );

            match_list.load_matchday(matchday, &path)?;
        }

        Ok(match_list)
    }

    /// Returns an iterator over all matchdays
    pub fn matchdays(&self) -> impl Iterator<Item = (&Matchday, &MatchdayAssessment)> {
        self.matchdays.iter()
    }

    /// Returns true if a specific matchday is contained
    pub fn contains(&self, matchday: Matchday) -> bool {
        self.matchdays.contains_key(&matchday)
    }

    /// Returns access to a specific matchday
    pub fn get(&self, matchday: Matchday) -> Option<&MatchdayAssessment> {
        self.matchdays.get(&matchday)
    }

    /// Inserts a new matchday
    pub fn insert(
        &mut self,
        matchday: Matchday,
        assessment: MatchdayAssessment,
    ) -> Result<(), InsertMatchError> {
        if self.contains(matchday) {
            return Err(InsertMatchError::ExistsAlready(matchday));
        }

        let path = self.matchday_path(matchday);

        if path.exists() {
            return Err(InsertMatchError::InconsistentState);
        }

        info!("Creating matchday file {}", path.to_string_lossy());
        let mut writer = csv::Writer::from_path(path)?;
        for (player, assessment) in assessment.assessments() {
            let entry = CsvEntry {
                last_name: player.last_name().to_string(),
                first_name: player.first_name().map(|s| s.to_string()),
                points: assessment.grade.map(|grade| grade.as_points()),
                goals: assessment.goals,
                yellow_red_cards: assessment.yr_cards,
                red_cards: assessment.red_cards,
            };

            writer.serialize(entry)?;
        }

        info!("Inserting matchday {}", matchday);
        self.matchdays.insert(matchday, assessment);

        Ok(())
    }

    /// Removes a matchday
    pub fn remove(&mut self, matchday: Matchday) -> Result<MatchdayAssessment, RemoveMatchError> {
        if !self.contains(matchday) {
            return Err(RemoveMatchError::NotFound(matchday.clone()));
        }

        let path = self.matchday_path(matchday);

        if !path.exists() || !path.is_file() {
            return Err(RemoveMatchError::InconsistentState);
        }

        info!("Removing matchday file {}", path.to_string_lossy());
        remove_file(path)?;

        info!("Removing matchday {}", matchday);
        Ok(self.matchdays.remove(&matchday).unwrap())
    }

    fn load_matchday(&mut self, matchday: Matchday, path: &Path) -> Result<(), LoadMatchesError> {
        let mut assessment = MatchdayAssessment::new();

        info!(
            "Loading matchday {} from file {}",
            matchday,
            path.to_string_lossy()
        );
        let mut reader = csv::Reader::from_path(path)?;
        for entry in reader.deserialize() {
            let CsvEntry {
                last_name,
                first_name,
                points,
                goals,
                yellow_red_cards,
                red_cards,
            } = entry?;

            let player = Player::new(last_name, first_name);
            let grade = match points {
                Some(points) => match Grade::from_points(points) {
                    Some(grade) => Some(grade),
                    None => {
                        return Err(LoadMatchesError::InvalidPoints(
                            matchday,
                            player.name(),
                            points,
                        ))
                    }
                },
                None => None,
            };

            let player_assessment = PlayerAssessment {
                grade,
                goals,
                yr_cards: yellow_red_cards,
                red_cards,
            };

            assessment.insert_assessment(player, player_assessment);
        }

        assert!(self.matchdays.insert(matchday, assessment).is_none());
        Ok(())
    }

    fn matchday_path(&self, matchday: Matchday) -> PathBuf {
        let mut path = self.directory.clone();
        path.push(format!("{}.csv", matchday));
        path
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct CsvEntry {
    last_name: String,
    first_name: Option<String>,
    points: Option<u8>,
    goals: u32,
    yellow_red_cards: u32,
    red_cards: u32,
}

/// Error while loading matches
#[derive(Error, Debug)]
pub enum LoadMatchesError {
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
    #[error("Invalid file in matches directory")]
    InvalidFile(#[from] InvalidFileError),
    #[error("Invalid file name / matchday")]
    InvalidMatchday(#[from] ParseMatchdayError),
    #[error("Error while parsing a clubs file")]
    ParseError(#[from] csv::Error),
    #[error("Invalid points entry ({0}/{1} - {2} points)")]
    InvalidPoints(Matchday, String, u8),
}

/// Error signaling an invalid file in the clubs directory
#[derive(Error, Debug)]
pub enum InvalidFileError {
    #[error("Invalid file extension: {0}")]
    InvalidFileExt(PathBuf),
    #[error("Missing file stem: {0}")]
    MissingFileStem(PathBuf),
}

/// Error while inserting a new matchday
#[derive(Error, Debug)]
pub enum InsertMatchError {
    #[error("Matchday {0} already exists")]
    ExistsAlready(Matchday),
    #[error("Database in inconsitent state")]
    InconsistentState, // TODO: add more invariants
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
    #[error("Error while serializing matchday")]
    SerializeError(#[from] csv::Error),
}

/// Error while removing a matchday
#[derive(Error, Debug)]
pub enum RemoveMatchError {
    #[error("Matchday {0} did not exist")]
    NotFound(Matchday),
    #[error("Database in inconsistent state")]
    InconsistentState, // TODO: add more invariants
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
}
