//! Database information about the clubs

use std::collections::BTreeMap;
use std::fs::{create_dir, read_dir, remove_file};
use std::io::Write;
use std::path::{Path, PathBuf};

use kicker_game::{Player, Position, Season, SeasonRound, Squad};
use log::{info, warn};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Collection of all clubs of the Bundesliga
#[derive(Debug)]
pub struct Bundesliga {
    clubs: BTreeMap<String, (Option<Squad>, Option<Squad>)>,
    player: BTreeMap<Player, (Option<String>, Option<String>)>,
    directory: PathBuf,
}

impl Bundesliga {
    /// Create a new empty Bundesliga
    pub fn new(path: PathBuf) -> Result<Bundesliga, std::io::Error> {
        create_dir(path.join(SeasonRound::First.to_string()))?;
        create_dir(path.join(SeasonRound::Second.to_string()))?;
        Ok(Bundesliga {
            clubs: BTreeMap::new(),
            player: BTreeMap::new(),
            directory: path,
        })
    }

    /// Load club squads from directory
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Bundesliga, LoadClubsError> {
        let path = path.as_ref().to_path_buf();

        let first = Self::load_round(path.join(SeasonRound::First.to_string()))?;
        let second = Self::load_round(path.join(SeasonRound::Second.to_string()))?;

        let mut clubs: BTreeMap<String, (Option<Squad>, Option<Squad>)> = BTreeMap::new();
        let mut player: BTreeMap<Player, (Option<String>, Option<String>)> = BTreeMap::new();

        for (club, squad) in first {
            for (p, _) in squad.player() {
                if player
                    .entry(p.clone())
                    .or_default()
                    .0
                    .replace(club.clone())
                    .is_some()
                {
                    warn!("!!!Player {} exists in multiple clubs!!!", p);
                }
            }

            clubs.entry(club).or_default().0 = Some(squad);
        }

        for (club, squad) in second {
            for (p, _) in squad.player() {
                if player
                    .entry(p.clone())
                    .or_default()
                    .1
                    .replace(club.clone())
                    .is_some()
                {
                    warn!("!!!Player {} exists in multiple clubs!!!", p);
                }
            }

            clubs.entry(club).or_default().1 = Some(squad);
        }

        Ok(Bundesliga {
            clubs,
            player,
            directory: path,
        })
    }

    fn load_round(path: PathBuf) -> Result<BTreeMap<String, Squad>, LoadClubsError> {
        let mut clubs = BTreeMap::new();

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

            let squad = Self::load_squad(path)?;

            clubs.insert(clubname, squad);
        }

        Ok(clubs)
    }

    fn load_squad(path: PathBuf) -> Result<Squad, LoadClubsError> {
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

        Ok(Squad::new(goalkeeper, defender, midfielder, forward))
    }

    /// Returns an iterator over all clubs
    pub fn clubs(&self, round: SeasonRound) -> impl Iterator<Item = (&str, &Squad)> {
        self.clubs
            .iter()
            .filter_map(move |(name, (first, second))| match round {
                SeasonRound::First => Some((name.as_str(), first.as_ref()?)),
                SeasonRound::Second => Some((name.as_str(), second.as_ref()?)),
            })
    }

    /// Returns true if a club is already contained
    pub fn contains(&self, round: SeasonRound, clubname: &str) -> bool {
        self.clubs
            .get(clubname)
            .map(|(first, second)| match round {
                SeasonRound::First => first.is_some(),
                SeasonRound::Second => second.is_some(),
            })
            .unwrap_or(false)
    }

    /// Returns access to a specific club
    pub fn get(&self, round: SeasonRound, clubname: &str) -> Option<&Squad> {
        self.clubs
            .get(clubname)
            .map(|(first, second)| match round {
                SeasonRound::First => first.as_ref(),
                SeasonRound::Second => second.as_ref(),
            })
            .flatten()
    }

    /// Returns a players club
    pub fn get_player_club(&self, round: SeasonRound, player: &Player) -> Option<&str> {
        self.player
            .get(player)
            .map(|(first, second)| match round {
                SeasonRound::First => first.as_ref().map(|s| s.as_str()),
                SeasonRound::Second => second.as_ref().map(|s| s.as_str()),
            })
            .flatten()
    }

    /// Inserts a new club
    pub fn insert(
        &mut self,
        round: SeasonRound,
        clubname: String,
        squad: Squad,
    ) -> Result<(), InsertClubError> {
        let (first, second) = self.clubs.entry(clubname.clone()).or_default();

        let exists_already = match round {
            SeasonRound::First => first.is_some(),
            SeasonRound::Second => second.is_some(),
        };

        if exists_already {
            return Err(InsertClubError::ExistsAlready(clubname));
        }

        let path = self.club_path(round, &clubname);

        if path.exists() {
            return Err(InsertClubError::InconsistentState);
        }

        let mut writer = csv::Writer::from_path(path)?;
        Self::serialize_players(&mut writer, squad.goalkeeper(), Position::Goalkeeper)?;
        Self::serialize_players(&mut writer, squad.defender(), Position::Defender)?;
        Self::serialize_players(&mut writer, squad.midfielder(), Position::Midfielder)?;
        Self::serialize_players(&mut writer, squad.forward(), Position::Forward)?;

        for (player, _) in squad.player() {
            let (first, second) = self.player.entry(player.clone()).or_default();

            if match round {
                SeasonRound::First => first.replace(clubname.clone()),
                SeasonRound::Second => second.replace(clubname.clone()),
            }
            .is_some()
            {
                warn!("!!!Player {} exists in multiple clubs!!!", player);
            }
        }

        let (first, second) = self.clubs.entry(clubname).or_default();

        match round {
            SeasonRound::First => first.replace(squad),
            SeasonRound::Second => second.replace(squad),
        };

        Ok(())
    }

    /// Removes a club
    ///
    /// Returns the squad of the club removed
    pub fn remove(&mut self, round: SeasonRound, clubname: &str) -> Result<Squad, RemoveClubError> {
        if !self.contains(round, clubname) {
            return Err(RemoveClubError::NotFound(clubname.to_string()));
        }

        let path = self.club_path(round, &clubname);

        if !path.exists() || !path.is_file() {
            return Err(RemoveClubError::InconsistentState);
        }

        remove_file(path)?;

        let (first, second) = self.clubs.get_mut(clubname).unwrap();

        let (squad, other) = match round {
            SeasonRound::First => (first.take().unwrap(), second),
            SeasonRound::Second => (second.take().unwrap(), first),
        };

        for (player, _) in squad.player() {
            if let Some((first, second)) = self.player.get_mut(player) {
                match round {
                    SeasonRound::First => *first = None,
                    SeasonRound::Second => *second = None,
                }

                if first.is_none() && second.is_none() {
                    self.player.remove(player);
                }
            }
        }

        if other.is_none() {
            self.clubs.remove(clubname);
        }

        Ok(squad)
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

    fn club_path(&self, round: SeasonRound, clubname: &str) -> PathBuf {
        self.directory
            .join(round.to_string())
            .join(format!("{}.csv", clubname))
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
