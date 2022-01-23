//! Database information about the manager

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::{
    create_dir, create_dir_all, read_dir, remove_dir, remove_dir_all, remove_file, File,
};
use std::path::{Path, PathBuf};

use kicker_game::manager::{LeagueAuthentification, ManagerLeague, ManagerTeam};
use kicker_game::{Season, SeasonRound};
use log::info;
use thiserror::Error;

#[derive(Debug)]
pub struct ManagerList {
    leagues: BTreeMap<Season, BTreeMap<String, ManagerLeague>>,
    directory: PathBuf,
}

impl ManagerList {
    /// Loads manager from disk
    pub fn init<P: AsRef<Path>>(path: P) -> Result<ManagerList, LoadLeagueError> {
        let path = path.as_ref().to_path_buf();
        if !path.exists() {
            info!("Creating manager directory {}", path.to_string_lossy());
            create_dir(&path)?;
        }

        let leagues = Self::load_leagues(&path)?;

        let manager_list = ManagerList {
            leagues,
            directory: path,
        };

        Ok(manager_list)
    }

    fn load_leagues(
        path: &Path,
    ) -> Result<BTreeMap<Season, BTreeMap<String, ManagerLeague>>, LoadLeagueError> {
        let mut leagues = BTreeMap::new();

        for entry in read_dir(path)? {
            let entry = entry?;
            let path = entry.path();

            let stem = match path.file_stem() {
                Some(stem) => stem.to_string_lossy().into_owned(),
                None => return Err(LoadLeagueError::MissingFileStem(path)),
            };

            let season: Season = stem
                .parse()
                .map_err(|err| LoadLeagueError::InvalidSeason(path.clone(), err))?;

            let season_leagues = Self::load_season(&path)?;

            assert!(leagues.insert(season, season_leagues).is_none());
        }

        Ok(leagues)
    }

    fn load_season(path: &Path) -> Result<BTreeMap<String, ManagerLeague>, LoadLeagueError> {
        let mut leagues = BTreeMap::new();

        for entry in read_dir(path)? {
            let entry = entry?;
            let path = entry.path();

            let stem = match path.file_stem() {
                Some(stem) => stem.to_string_lossy().into_owned(),
                None => return Err(LoadLeagueError::MissingFileStem(path)),
            };

            let league = Self::load_league(&path)?;

            assert!(leagues.insert(stem, league).is_none());
        }

        Ok(leagues)
    }

    fn load_league(path: &Path) -> Result<ManagerLeague, LoadLeagueError> {
        let mut managers = BTreeMap::new();
        let mut authentification = Option::None;

        for entry in read_dir(path)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                let stem = match path.file_stem() {
                    Some(stem) => stem.to_string_lossy().into_owned(),
                    None => return Err(LoadLeagueError::MissingFileStem(path)),
                };

                let round: SeasonRound = stem
                    .parse()
                    .map_err(|err| LoadLeagueError::InvalidSeasonRound(path.clone(), err))?;

                let teams = Self::load_round(&path)?;

                assert!(managers.insert(round, teams).is_none());
            } else {
                if path.file_name() != Some(&OsString::from("auth.json")) {
                    return Err(LoadLeagueError::AuthError(
                        LoadAuthentificationError::InvalidFile(path),
                    ));
                }

                authentification = Some(Self::load_auth(&path)?);
            }
        }

        let league = ManagerLeague {
            managers,
            authentification,
        };

        Ok(league)
    }

    fn load_round(path: &Path) -> Result<BTreeMap<String, ManagerTeam>, LoadLeagueError> {
        let mut teams = BTreeMap::new();

        for entry in read_dir(path)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension() != Some(OsStr::new("json")) {
                return Err(LoadManagerError::InvalidFileExt(path).into());
            }

            let manager = match path.file_stem() {
                Some(stem) => stem.to_string_lossy().into_owned(),
                None => return Err(LoadLeagueError::MissingFileStem(path)),
            };

            let team = Self::load_team(&path)?;

            assert!(teams.insert(manager, team).is_none());
        }

        Ok(teams)
    }

    fn load_team(path: &Path) -> Result<ManagerTeam, LoadManagerError> {
        info!("Loading manager team file {}", path.to_string_lossy());
        let file = File::open(path)?;
        let team: ManagerTeam = serde_json::from_reader(file)?;
        Ok(team)
    }

    fn load_auth(path: &Path) -> Result<LeagueAuthentification, LoadAuthentificationError> {
        info!("Loading authentification file {}", path.to_string_lossy());
        let file = File::open(path)?;
        let auth: LeagueAuthentification = serde_json::from_reader(file)?;
        Ok(auth)
    }

    /// Returns an iterator over all leagues
    pub fn leagues(&self, season: Season) -> impl Iterator<Item = (&String, &ManagerLeague)> {
        OptionIter {
            iter: self.leagues.get(&season).map(|leagues| leagues.iter()),
        }
    }

    /// Returns a specific manager league
    pub fn league(&self, season: Season, league: &str) -> Option<&ManagerLeague> {
        self.leagues(season)
            .find(|(name, _)| name.as_str() == league)
            .map(|(_, league)| league)
    }

    /// Returns an iterator over managers in a league
    pub fn manager(
        &self,
        season: Season,
        league: &str,
        round: SeasonRound,
    ) -> impl Iterator<Item = (&String, &ManagerTeam)> {
        let manager = self
            .league(season, league)
            .map(|league| league.managers.get(&round))
            .flatten();

        OptionIter {
            iter: manager.map(|manager| manager.iter()),
        }
    }

    /// Returns a specific manager
    pub fn get(
        &self,
        season: Season,
        league: &str,
        round: SeasonRound,
        manager: &str,
    ) -> Option<&ManagerTeam> {
        self.league(season, league)
            .map(|league| league.managers.get(&round))
            .flatten()
            .map(|managers| managers.get(manager))
            .flatten()
    }

    /// Returns true if the league is contained
    pub fn contains_league(&self, season: Season, league: &str) -> bool {
        self.league(season, league).is_some()
    }

    /// Returns league authentification
    pub fn get_league_authentification(
        &self,
        season: Season,
        league: &str,
    ) -> Option<&LeagueAuthentification> {
        self.league(season, league)
            .map(|league| league.authentification.as_ref())
            .flatten()
    }

    /// Sets the authentification for a league
    pub fn set_league_authentification(
        &mut self,
        season: Season,
        league_name: String,
        auth: LeagueAuthentification,
    ) -> Result<(), SetAuthentificationError> {
        let path = self.auth_path(season, &league_name);

        if let Some(leagues) = self.leagues.get_mut(&season) {
            if let Some(league) = leagues.get_mut(&league_name) {
                if league.authentification.is_some() {
                    info!("Removing previous authentification settings");

                    remove_file(&path)?;
                }

                if auth.username.is_empty() && auth.password.is_empty() {
                    league.authentification = None;
                } else {
                    info!("Creating authentification file {}", path.to_string_lossy());
                    let file = File::create(path)?;
                    serde_json::to_writer_pretty(file, &auth)?;

                    info!("Inserting authentification for {}/{}", league_name, season);
                    league.authentification = Some(auth);
                }

                return Ok(());
            }
        }

        Err(SetAuthentificationError::LeagueNotFound(
            season,
            league_name,
        ))
    }

    /// Returns true if a manager is contained
    pub fn contains_manager(
        &self,
        season: Season,
        league: &str,
        round: SeasonRound,
        manager: &str,
    ) -> bool {
        self.get(season, league, round, manager).is_some()
    }

    /// Inserts a new league
    pub fn insert_league(
        &mut self,
        season: Season,
        league: String,
    ) -> Result<(), InsertLeagueError> {
        let path = self.league_path(season, &league);

        let leagues = self.leagues.entry(season).or_default();

        if leagues.contains_key(&league) {
            return Err(InsertLeagueError::ExistsAlready(league));
        }

        if path.exists() {
            return Err(InsertLeagueError::InconsistentState);
        }

        info!("Creating league directory {}", path.to_string_lossy());
        create_dir_all(path)?;

        info!("Inserting new league: {}", league);
        leagues.insert(league, Default::default());
        Ok(())
    }

    /// Removes a league
    pub fn remove_league(&mut self, season: Season, league: &str) -> Result<(), RemoveLeagueError> {
        let path = self.league_path(season, league);

        if let Some(leagues) = self.leagues.get_mut(&season) {
            let manager_league = leagues.get_mut(league);
            match manager_league {
                Some(l) => {
                    if l.managers
                        .get(&SeasonRound::First)
                        .map(|manager| manager.len())
                        .unwrap_or(0)
                        != 0
                        || l.managers
                            .get(&SeasonRound::Second)
                            .map(|manager| manager.len())
                            .unwrap_or(0)
                            != 0
                    {
                        return Err(RemoveLeagueError::NotEmpty(season, league.to_string()));
                    }
                }
                None => {
                    return Err(RemoveLeagueError::NotFound(season, league.to_string()));
                }
            };

            info!("Removing league directory {}", path.to_string_lossy());
            remove_dir_all(path)?;

            info!("Removing league {}", league);
            assert!(leagues.remove(league).is_some());

            Ok(())
        } else {
            Err(RemoveLeagueError::NotFound(season, league.to_string()))
        }
    }

    /// Inserts a new manager
    pub fn insert_manager(
        &mut self,
        season: Season,
        league_name: &str,
        round: SeasonRound,
        name: String,
        team: ManagerTeam,
    ) -> Result<(), InsertManagerError> {
        let round_path = self.round_path(season, league_name, round);
        let path = self.manager_path(season, league_name, round, &name);

        if let Some(leagues) = self.leagues.get_mut(&season) {
            if let Some(league) = leagues.get_mut(league_name) {
                let teams = league.managers.entry(round).or_default();

                if teams.contains_key(&name) {
                    return Err(InsertManagerError::ExistsAlready(
                        league_name.to_string(),
                        season,
                        round,
                        name.to_string(),
                    ));
                }

                if !round_path.exists() {
                    create_dir(round_path)?;
                }

                info!("Creating manager file {}", path.to_string_lossy());
                let file = File::create(path)?;
                serde_json::to_writer_pretty(file, &team)?;

                info!("Inserting manager {}", name);
                assert!(teams.insert(name, team).is_none());
                return Ok(());
            }
        }

        Err(InsertManagerError::LeagueNotFound(
            season,
            league_name.to_string(),
        ))
    }

    /// Removes a manager
    pub fn remove_manager(
        &mut self,
        season: Season,
        league_name: &str,
        round: SeasonRound,
        name: &str,
    ) -> Result<ManagerTeam, RemoveManagerError> {
        let path = self.manager_path(season, league_name, round, name);

        if let Some(leagues) = self.leagues.get_mut(&season) {
            if let Some(league) = leagues.get_mut(league_name) {
                if let Some(managers) = league.managers.get_mut(&round) {
                    if managers.contains_key(name) {
                        info!("Removing manager file {}", path.to_string_lossy());
                        remove_file(path)?;

                        info!("Removing manager: {}", name);
                        return Ok(managers.remove(name).unwrap());
                    }
                }
            }
        }

        Err(RemoveManagerError::NotFound(
            league_name.to_string(),
            season,
            round,
            name.to_string(),
        ))
    }

    fn league_path(&self, season: Season, league: &str) -> PathBuf {
        let mut path = self.directory.clone();
        path.push(season.to_string());
        path.push(league);
        path
    }

    fn round_path(&self, season: Season, league: &str, round: SeasonRound) -> PathBuf {
        let mut path = self.league_path(season, league);
        path.push(round.to_string());
        path
    }

    fn manager_path(
        &self,
        season: Season,
        league: &str,
        round: SeasonRound,
        manager: &str,
    ) -> PathBuf {
        let mut path = self.round_path(season, league, round);
        path.push(format!("{}.json", manager));
        path
    }

    fn auth_path(&self, season: Season, league: &str) -> PathBuf {
        let mut path = self.league_path(season, league);
        path.push("auth.json");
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
    #[error("Invalid league directory: {0}")]
    InvalidLeague(PathBuf),
    #[error("Invalid season directory: {0}")]
    InvalidSeason(PathBuf, #[source] kicker_game::ParseSeasonError),
    #[error("Invalid season round directory: {0}")]
    InvalidSeasonRound(PathBuf, #[source] kicker_game::ParseSeasonRoundError),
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
    //#[error("Invalid file in manager directory")]
    //InvalidFile(#[from] InvalidFileError),
    #[error("Invalid file extension: {0}")]
    InvalidFileExt(PathBuf),
    #[error("Error while parsing a manager file")]
    ParseError(#[from] serde_json::Error),
}

/// Error while loading league authentification
#[derive(Error, Debug)]
pub enum LoadAuthentificationError {
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
    #[error("Invalid file name: {0}")]
    InvalidFile(PathBuf),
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
    #[error("League {0}/{1} did not exist")]
    LeagueNotFound(Season, String),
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
    #[error("League {0}/{1} is not empty")]
    NotEmpty(Season, String),
    #[error("League {0}/{1} did not exist")]
    NotFound(Season, String),
    #[error("Database in inconsistent state")]
    InconsistentState, // TODO: add more invariants
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
}

/// Error while inserting a new manager
#[derive(Error, Debug)]
pub enum InsertManagerError {
    #[error("League {0}/{1} does not exist")]
    LeagueNotFound(Season, String),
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

pub struct OptionIter<T, I: Iterator<Item = T>> {
    iter: Option<I>,
}

impl<T, I: Iterator<Item = T>> Iterator for OptionIter<T, I> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.iter {
            Some(leagues) => leagues.next(),
            None => None,
        }
    }
}
