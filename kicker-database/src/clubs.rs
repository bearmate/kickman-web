//! Database information about the clubs

use std::collections::BTreeMap;
use std::fs::{create_dir, read_dir, remove_file};
use std::io::Write;
use std::path::{Path, PathBuf};

use kicker_game::{Player, Position, Squad};
use log::{info, warn};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Collection of all clubs of the Bundesliga
#[derive(Debug, Default)]
pub struct Bundesliga {
    clubs: BTreeMap<String, Squad>,
    player: BTreeMap<Player, String>,
    directory: PathBuf,
}

impl Bundesliga {
    /// Load club squads from directory
    pub fn init<P: AsRef<Path>>(path: P) -> Result<Bundesliga, LoadClubsError> {
        let mut bundesliga = Bundesliga {
            clubs: BTreeMap::new(),
            player: BTreeMap::new(),
            directory: path.as_ref().to_path_buf(),
        };

        let path = path.as_ref().to_path_buf();
        if !path.exists() {
            info!("Creating clubs directory {}", path.to_string_lossy());
            create_dir(&path)?;
        }

        for entry in read_dir(path)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().map(|ext| ext != "csv").unwrap_or(true) {
                return Err(InvalidFileError::InvalidFileExt(path).into());
            }

            let clubname = match path.file_stem() {
                Some(stem) => stem.to_string_lossy().into_owned(),
                None => return Err(InvalidFileError::MissingFileStem(path).into()),
            };

            info!(
                "Loading club {} from file {}",
                clubname,
                path.to_string_lossy()
            );
            bundesliga.load_club(clubname, &path)?;
        }

        Ok(bundesliga)
    }

    /// Returns an iterator over all clubs
    pub fn clubs(&self) -> impl Iterator<Item = (&str, &Squad)> {
        self.clubs
            .iter()
            .map(|(name, squad)| (name.as_str(), squad))
    }

    /// Returns true if a club is already contained
    pub fn contains(&self, clubname: &str) -> bool {
        self.clubs.contains_key(clubname)
    }

    /// Returns access to a specific club
    pub fn get(&self, clubname: &str) -> Option<&Squad> {
        self.clubs.get(clubname)
    }

    /// Returns a players club
    pub fn get_player_club(&self, player: &Player) -> Option<&str> {
        self.player.get(player).map(|s| s.as_str())
    }

    /// Inserts a new club
    pub fn insert(&mut self, clubname: String, squad: Squad) -> Result<(), InsertClubError> {
        if self.contains(&clubname) {
            return Err(InsertClubError::ExistsAlready(clubname));
        }

        let path = self.club_path(&clubname);

        if path.exists() {
            return Err(InsertClubError::InconsistentState);
        }

        let mut writer = csv::Writer::from_path(path)?;
        Self::serialize_players(&mut writer, squad.goalkeeper(), Position::Goalkeeper)?;
        Self::serialize_players(&mut writer, squad.defender(), Position::Defender)?;
        Self::serialize_players(&mut writer, squad.midfielder(), Position::Midfielder)?;
        Self::serialize_players(&mut writer, squad.forward(), Position::Forward)?;

        for (player, _) in squad.player() {
            if self
                .player
                .insert(player.clone(), clubname.clone())
                .is_some()
            {
                warn!("!!!Player {} exists in multiple clubs!!!", player);
            }
        }

        self.clubs.insert(clubname, squad);

        Ok(())
    }

    /// Removes a club
    ///
    /// Returns the squad of the club removed
    pub fn remove(&mut self, clubname: &str) -> Result<Squad, RemoveClubError> {
        if !self.contains(clubname) {
            return Err(RemoveClubError::NotFound(clubname.to_string()));
        }

        let path = self.club_path(&clubname);

        if !path.exists() || !path.is_file() {
            return Err(RemoveClubError::InconsistentState);
        }

        remove_file(path)?;

        for (player, _) in self.clubs.get(clubname).unwrap().player() {
            self.player.remove(player);
        }

        Ok(self.clubs.remove(clubname).unwrap())
    }

    fn serialize_players<'a, P: Iterator<Item = &'a Player>, W: Write>(
        writer: &mut csv::Writer<W>,
        players: P,
        position: Position,
    ) -> Result<(), InsertClubError> {
        for player in players {
            let entry = CsvEntry {
                last_name: player.last_name().to_string(),
                first_name: player.first_name().map(|name| name.to_string()),
                position,
            };
            writer.serialize(entry)?;
        }
        Ok(())
    }

    fn load_club(&mut self, name: String, path: &Path) -> Result<(), LoadClubsError> {
        let mut goalkeeper = Vec::new();
        let mut defender = Vec::new();
        let mut midfielder = Vec::new();
        let mut forward = Vec::new();

        let mut reader = csv::Reader::from_path(path)?;

        for record in reader.deserialize() {
            let CsvEntry {
                last_name,
                first_name,
                position,
            } = record?;
            let player = Player::new(last_name, first_name);
            match position {
                Position::Goalkeeper => goalkeeper.push(player),
                Position::Defender => defender.push(player),
                Position::Midfielder => midfielder.push(player),
                Position::Forward => forward.push(player),
            }
        }

        let squad = Squad::new(goalkeeper, defender, midfielder, forward);

        for (player, _) in squad.player() {
            if self.player.insert(player.clone(), name.clone()).is_some() {
                warn!("!!!Player {} exists in multiple clubs!!!", player);
            }
        }

        self.clubs.insert(name, squad);
        Ok(())
    }

    fn club_path(&self, clubname: &str) -> PathBuf {
        let mut path = self.directory.clone();
        path.push(format!("{}.csv", clubname));
        path
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct CsvEntry {
    last_name: String,
    first_name: Option<String>,
    position: Position,
}

/// Error while loading club data
#[derive(Error, Debug)]
pub enum LoadClubsError {
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
    #[error("Invalid file in clubs directory")]
    InvalidFile(#[from] InvalidFileError),
    #[error("Error while parsing a clubs file")]
    ParseError(#[from] csv::Error),
}

/// Error signaling an invalid file in the clubs directory
#[derive(Error, Debug)]
pub enum InvalidFileError {
    #[error("Invalid file extension: {0}")]
    InvalidFileExt(PathBuf),
    #[error("Missing file stem: {0}")]
    MissingFileStem(PathBuf),
}

/// Error while inserting a new club
#[derive(Error, Debug)]
pub enum InsertClubError {
    #[error("Club already exists")]
    ExistsAlready(String),
    #[error("Database in inconsitent state")]
    InconsistentState, // TODO: add more invariants
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
    #[error("Error while serializing club")]
    SerializeError(#[from] csv::Error),
}

/// Error while removing a club
#[derive(Error, Debug)]
pub enum RemoveClubError {
    #[error("Club did not exist")]
    NotFound(String),
    #[error("Database in inconsistent state")]
    InconsistentState, // TODO: add more invariants
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
}
