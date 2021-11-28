//! Database information about the manager

use std::collections::BTreeMap;
use std::fs::{create_dir, read_dir, remove_dir, remove_file, File};
use std::path::{Path, PathBuf};

use kicker_game::manager::{LeagueAuthentification, ManagerLeague, ManagerTeam};
use kicker_game::{Season, SeasonRound};
use log::info;
use thiserror::Error;

#[derive(Debug)]
pub struct ManagerList {
    empty: ManagerLeague,
    leagues: BTreeMap<String, ManagerLeague>,
    directory: PathBuf,
}

impl ManagerList {
    /// Loads manager from disk
    pub fn init<P: AsRef<Path>>(path: P) -> Result<ManagerList, LoadLeagueError> {
        let mut manager_list = ManagerList {
            empty: Default::default(),
            leagues: BTreeMap::new(),
            directory: path.as_ref().to_path_buf(),
        };

        let path = path.as_ref().to_path_buf();
        if !path.exists() {
            info!("Creating manager directory {}", path.to_string_lossy());
            create_dir(&path)?;
        }

        for entry in read_dir(path)? {
            let entry = entry?;
            let path = entry.path();

            if !path.is_dir() {
                return Err(LoadLeagueError::InvalidLeague(path));
            }

            let stem = match path.file_stem() {
                Some(stem) => stem.to_string_lossy().into_owned(),
                None => return Err(LoadLeagueError::MissingFileStem(path)),
            };

            let league_name = stem;

            info!("Loading league: {}", league_name);
            manager_list.load_league(league_name, path)?;
        }

        Ok(manager_list)
    }

    /// Returns an iterator over all leagues
    pub fn leagues(&self) -> impl Iterator<Item = &str> {
        self.leagues.iter().map(|(league, _)| league.as_str())
    }

    /// Returns an iterator over manager
    pub fn manager(
        &self,
        league: &str,
        season: Season,
        round: SeasonRound,
    ) -> impl Iterator<Item = (&str, &ManagerTeam)> {
        self.leagues
            .get(league)
            .unwrap_or(&self.empty)
            .managers
            .iter()
            .filter(move |((_, s, r), _)| season == *s && round == *r)
            .map(|((manager, _, _), team)| (manager.as_str(), team))
    }

    /// Returns a specific manager
    pub fn get(
        &self,
        league: &str,
        season: Season,
        round: SeasonRound,
        manager: &str,
    ) -> Option<&ManagerTeam> {
        self.leagues
            .get(league)?
            .managers
            .get(&(manager.to_string(), season, round))
    }

    /// Returns true if the league is contained
    pub fn contains_league(&self, league: &str) -> bool {
        self.leagues.contains_key(league)
    }

    /// Returns league authentification
    pub fn get_league_authentification(
        &self,
        league: &str,
        season: Season,
    ) -> Option<&LeagueAuthentification> {
        self.leagues
            .get(league)
            .map(|league| league.authentifications.get(&season))
            .flatten()
    }

    /// Sets the authentification for a league
    pub fn set_league_authentification(
        &mut self,
        league_name: String,
        season: Season,
        auth: LeagueAuthentification,
    ) -> Result<(), SetAuthentificationError> {
        let path = self.auth_path(&league_name, season);

        if let Some(league) = self.leagues.get_mut(&league_name) {
            if league.authentifications.contains_key(&season) {
                return Err(SetAuthentificationError::ExistsAlready(league_name));
            }

            info!("Creating authentification file {}", path.to_string_lossy());
            let file = File::create(path)?;
            serde_json::to_writer_pretty(file, &auth)?;

            info!("Inserting authentification for {}/{}", league_name, season);
            assert!(league.authentifications.insert(season, auth).is_none());
            Ok(())
        } else {
            Err(SetAuthentificationError::LeagueNotFound(league_name))
        }
    }

    /// Returns true if a manager is contained
    pub fn contains_manager(
        &self,
        league: &str,
        season: Season,
        round: SeasonRound,
        manager: &str,
    ) -> bool {
        self.leagues
            .get(league)
            .map(|league| {
                league
                    .managers
                    .contains_key(&(manager.to_string(), season, round))
            })
            .unwrap_or(false)
    }

    /// Inserts a new league
    pub fn insert_league(&mut self, league: String) -> Result<(), InsertLeagueError> {
        if self.leagues.contains_key(&league) {
            return Err(InsertLeagueError::ExistsAlready(league));
        }

        let path = self.league_path(&league);

        if path.exists() {
            return Err(InsertLeagueError::InconsistentState);
        }

        info!("Creating league directory {}", path.to_string_lossy());
        create_dir(path)?;

        info!("Inserting new league: {}", league);
        self.leagues.insert(league, Default::default());
        Ok(())
    }

    /// Removes a league
    pub fn remove_league(&mut self, league: &str) -> Result<(), RemoveLeagueError> {
        match self.leagues.get(league) {
            Some(l) if l.managers.len() != 0 => {
                return Err(RemoveLeagueError::NotEmpty(league.to_string()))
            }
            None => return Err(RemoveLeagueError::NotFound(league.to_string())),
            _ => (),
        };

        let path = self.league_path(league);

        if !path.exists() || !path.is_dir() {
            return Err(RemoveLeagueError::InconsistentState);
        }

        info!("Removing league directory {}", path.to_string_lossy());
        remove_dir(path)?;

        info!("Removing league {}", league);
        assert!(self.leagues.remove(league).is_some());

        Ok(())
    }

    /// Inserts a new manager
    pub fn insert_manager(
        &mut self,
        league: &str,
        season: Season,
        round: SeasonRound,
        name: String,
        team: ManagerTeam,
    ) -> Result<(), InsertManagerError> {
        let path = self.manager_path(league, season, round, &name);

        let manager = self
            .leagues
            .get_mut(league)
            .ok_or_else(|| InsertManagerError::LeagueNotFound(league.to_string()))?;
        let manager = &mut manager.managers;

        if manager.contains_key(&(name.clone(), season, round)) {
            return Err(InsertManagerError::ExistsAlready(
                league.to_string(),
                season,
                round,
                name.to_string(),
            ));
        }

        info!("Creating manager file {}", path.to_string_lossy());
        let file = File::create(path)?;
        serde_json::to_writer_pretty(file, &team)?;

        info!("Inserting manager {}", name);
        assert!(manager.insert((name, season, round), team).is_none());
        Ok(())
    }

    /// Removes a manager
    pub fn remove_manager(
        &mut self,
        league: &str,
        season: Season,
        round: SeasonRound,
        name: &str,
    ) -> Result<ManagerTeam, RemoveManagerError> {
        let path = self.manager_path(league, season, round, name);

        let manager = self
            .leagues
            .get_mut(league)
            .ok_or_else(|| RemoveManagerError::LeagueNotFound(league.to_string()))?;
        let manager = &mut manager.managers;

        let key = (name.to_string(), season, round);

        if !manager.contains_key(&key) {
            return Err(RemoveManagerError::NotFound(
                league.to_string(),
                season,
                round,
                name.to_string(),
            ));
        }

        info!("Removing manager file {}", path.to_string_lossy());
        remove_file(path)?;

        info!("Removing manager: {}", name);
        Ok(manager.remove(&key).unwrap())
    }

    fn load_league<P: AsRef<Path>>(
        &mut self,
        name: String,
        path: P,
    ) -> Result<(), LoadLeagueError> {
        let mut league = ManagerLeague {
            managers: BTreeMap::new(),
            authentifications: BTreeMap::new(),
        };

        for entry in read_dir(path)? {
            let entry = entry?;
            let path = entry.path();

            let stem = match path.file_stem() {
                Some(stem) => stem.to_string_lossy().into_owned(),
                None => return Err(LoadLeagueError::MissingFileStem(path)),
            };

            match path.extension().map(|ext| ext.to_str()).flatten() {
                Some("team") => Self::load_team(&mut league, stem, path)?,
                Some("auth") => Self::load_auth(&mut league, stem, path)?,
                _ => return Err(LoadLeagueError::InvalidFileExt(path)),
            };
        }

        assert!(self.leagues.insert(name, league).is_none());
        Ok(())
    }

    fn load_team(
        league: &mut ManagerLeague,
        name: String,
        path: PathBuf,
    ) -> Result<(), LoadManagerError> {
        let mut parts = name.split('_');
        let manager = parts
            .next()
            .ok_or_else(|| InvalidFileError::MissingManagerName(path.clone()))?
            .to_string();
        let season: Season = parts
            .next()
            .ok_or_else(|| InvalidFileError::MissingSeason(path.clone()))?
            .parse()
            .map_err(|err| InvalidFileError::InvalidSeason(path.clone(), err))?;
        let round: SeasonRound = parts
            .next()
            .ok_or_else(|| InvalidFileError::MissingSeasonRound(path.clone()))?
            .parse()
            .map_err(|err| InvalidFileError::InvalidSeasonRound(path.clone(), err))?;
        if parts.next().is_some() {
            return Err(InvalidFileError::InvalidFormat(path).into());
        }

        info!(
            "Loading manager team {} ({}/{}) from file {}",
            manager,
            season,
            round,
            path.to_string_lossy()
        );
        let file = File::open(path)?;
        let team: ManagerTeam = serde_json::from_reader(file)?;

        assert!(league
            .managers
            .insert((manager, season, round), team)
            .is_none());

        Ok(())
    }

    fn load_auth(
        league: &mut ManagerLeague,
        name: String,
        path: PathBuf,
    ) -> Result<(), LoadAuthentificationError> {
        let season: Season = name
            .parse()
            .map_err(|err| InvalidFileError::InvalidSeason(path.clone(), err))?;

        info!("Loading authentification file for season {}", season);
        let file = File::open(path)?;
        let auth: LeagueAuthentification = serde_json::from_reader(file)?;

        assert!(league.authentifications.insert(season, auth).is_none());
        Ok(())
    }

    fn league_path(&self, league: &str) -> PathBuf {
        let mut path = self.directory.clone();
        path.push(league);
        path
    }

    fn manager_path(
        &self,
        league: &str,
        season: Season,
        round: SeasonRound,
        manager: &str,
    ) -> PathBuf {
        let mut path = self.league_path(league);
        path.push(format!("{}_{}_{}.team", manager, season, round));
        path
    }

    fn auth_path(&self, league: &str, season: Season) -> PathBuf {
        let mut path = self.league_path(league);
        path.push(format!("{}.auth", season));
        path
    }
}

/// Error while loading a league
#[derive(Error, Debug)]
pub enum LoadLeagueError {
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
    #[error("Missing file stem: {0}")]
    MissingFileStem(PathBuf),
    #[error("Invalid file extension: {0}")]
    InvalidFileExt(PathBuf),
    #[error("League file {0} is not a directory")]
    InvalidLeague(PathBuf),
    #[error("Error while loading a manager team")]
    ManagerError(#[from] LoadManagerError),
    #[error("Error while loading a league authentification")]
    AuthError(#[from] LoadAuthentificationError),
}

/// Error while loading manager
#[derive(Error, Debug)]
pub enum LoadManagerError {
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
    #[error("Invalid file in manager directory")]
    InvalidFile(#[from] InvalidFileError),
    #[error("Error while parsing a manager file")]
    ParseError(#[from] serde_json::Error),
}

/// Error while loading league authentification
#[derive(Error, Debug)]
pub enum LoadAuthentificationError {
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
    #[error("Invalid file in manager directory")]
    InvalidFile(#[from] InvalidFileError),
    #[error("Error while parsing a authentification file")]
    ParseError(#[from] serde_json::Error),
}

/// Error signaling an invalid file in the clubs directory
#[derive(Error, Debug)]
pub enum InvalidFileError {
    #[error("Manager file {0} is missing a manager name")]
    MissingManagerName(PathBuf),
    #[error("Manager file {0} is missing a season")]
    MissingSeason(PathBuf),
    #[error("Manager file {0} is missing a season round")]
    MissingSeasonRound(PathBuf),
    #[error("Manager file {0} has invalid season")]
    InvalidSeason(PathBuf, #[source] kicker_game::ParseSeasonError),
    #[error("Manager file {0} has invalid season round")]
    InvalidSeasonRound(PathBuf, #[source] kicker_game::ParseSeasonRoundError),
    #[error("Manager file {0} has invalid format")]
    InvalidFormat(PathBuf),
}

/// Error while inserting a new league
#[derive(Error, Debug)]
pub enum InsertLeagueError {
    #[error("League {0} already exists")]
    ExistsAlready(String),
    #[error("Database in inconsitent state")]
    InconsistentState, // TODO: add more invariants
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
}

/// Error while setting a league authentification
#[derive(Error, Debug)]
pub enum SetAuthentificationError {
    #[error("League {0} did not exist")]
    LeagueNotFound(String),
    #[error("Authentification for league {0} already exists")]
    ExistsAlready(String),
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
    #[error("Error while serializing authentification")]
    SerializeError(#[from] serde_json::Error),
}

/// Error while removing a league
#[derive(Error, Debug)]
pub enum RemoveLeagueError {
    #[error("League {0} is not empty")]
    NotEmpty(String),
    #[error("League {0} did not exist")]
    NotFound(String),
    #[error("Database in inconsistent state")]
    InconsistentState, // TODO: add more invariants
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
}

/// Error while inserting a new manager
#[derive(Error, Debug)]
pub enum InsertManagerError {
    #[error("League {0} does not exist")]
    LeagueNotFound(String),
    #[error("Manager {0}/{3} for season {1} ({2}) already exists")]
    ExistsAlready(String, Season, SeasonRound, String),
    #[error("Database in inconsitent state")]
    InconsistentState, // TODO: add more invariants
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
    #[error("Error while serializing manager")]
    SerializeError(#[from] serde_json::Error),
}

/// Error while removing a manager
#[derive(Error, Debug)]
pub enum RemoveManagerError {
    #[error("League {0} does not exist")]
    LeagueNotFound(String),
    #[error("Manager {0}/{3} did not exist for season {1} ({2})")]
    NotFound(String, Season, SeasonRound, String),
    #[error("Database in inconsistent state")]
    InconsistentState, // TODO: add more invariants
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
}
