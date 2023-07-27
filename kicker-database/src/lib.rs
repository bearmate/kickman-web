//! Database for the kicker manager game
//!
//! Currently the database is implemented with a simple specific directory
//! structure containing some csv and json files containing the data.
//!
//! * ``/clubs/`` - contains information about the Bundesliga clubs
//!   * ``/clubs/<club>.csv`` - information about all players in the club
//! * ``/manager/`` - contains information about all managers of the game
//!   * ``/clubs/<league>/ - contains information about all managers of the
//!     league <league>
//!     * ``/clubs/<league>/<manager>_<season>_<season round>.json`` - contains
//!       information about all players of the team of manager <manager> in
//!       round <season round> of season <season>
//! * ``/matches/`` - contains information about the matches
//!   * ``/matches/<season>_<matchday>.csv - information about the match
//!     <matchday> of season <season>
//!
//! The content of the database will currently be loaded into memory at
//! initialization, changes to the files while running will not result in
//! changes to the database unless the changes were done with the API of it.
//!
//! Support for ``clubs``, ``manager`` and ``matches`` can also be selectively
//! enabled by disabling the default features of the crate and enabling the
//! features manually.

#![allow(unused_imports)]

use std::collections::BTreeMap;
use std::error::Error;
use std::fs::{create_dir, read_dir, FileType};
use std::path::{Path, PathBuf};
use std::str::FromStr;

#[cfg(feature = "clubs")]
use clubs::{InsertClubError, LoadClubsError, RemoveClubError};
#[cfg(feature = "manager")]
use manager::{
    InsertLeagueError, InsertManagerError, LoadLeagueError, RemoveLeagueError, RemoveManagerError,
    SetAuthentificationError,
};
#[cfg(feature = "matches")]
use matches::{InsertMatchError, LoadMatchesError, RemoveMatchError};

use kicker_game::assessment::MatchdayAssessment;
use kicker_game::manager::{LeagueAuthentification, ManagerLeague, ManagerTeam};
use kicker_game::{Matchday, ParseSeasonError, Player, Season, SeasonMatchday, SeasonRound, Squad};
use log::{info, warn};
use thiserror::Error;

#[cfg(feature = "clubs")]
pub mod clubs;
#[cfg(feature = "manager")]
pub mod manager;
#[cfg(feature = "matches")]
pub mod matches;

#[derive(Debug)]
struct Data {
    #[cfg(feature = "clubs")]
    clubs: clubs::Bundesliga,
    #[cfg(feature = "manager")]
    manager: manager::ManagerList,
    #[cfg(feature = "matches")]
    matches: matches::MatchList,
}

impl Data {
    fn new(path: &Path) -> Result<Data, std::io::Error> {
        #[cfg(feature = "clubs")]
        create_dir(path.join("clubs"))?;
        #[cfg(feature = "manager")]
        create_dir(path.join("manager"))?;
        #[cfg(feature = "matches")]
        create_dir(path.join("matches"))?;

        Ok(Data {
            #[cfg(feature = "clubs")]
            clubs: clubs::Bundesliga::new(path.join("clubs"))?,
            #[cfg(feature = "manager")]
            manager: manager::ManagerList::new(path.join("manager"))?,
            #[cfg(feature = "matches")]
            matches: matches::MatchList::new(path.join("matches"))?,
        })
    }
}

/// Database for the kicker manager game
///
/// For more details see the crate documentation
#[derive(Debug)]
pub struct Database {
    data: BTreeMap<Season, Data>,
    path: PathBuf,
}

impl Database {
    pub fn init(path: &Path) -> Result<Database, LoadError> {
        let directory = path.to_path_buf();

        if !directory.exists() {
            info!(
                "Creating database directory {}",
                directory.to_string_lossy()
            );
            create_dir(&directory)?;
        }

        let mut data = BTreeMap::new();

        for entry in read_dir(&directory)? {
            let entry = entry?;
            let path = entry.path();

            if !entry.file_type()?.is_dir() {
                warn!(
                    "Found unexpected file in database: {}",
                    path.to_string_lossy()
                );
                continue;
            }

            let name = path.file_name().expect("Directory should have a name?");
            let season = Season::from_str(&name.to_string_lossy())?;

            let prev = data.insert(season, Self::load_data(path)?);
            if prev.is_some() {
                return Err(LoadError::SeasonDuplicate(season));
            }
        }

        let path = path.to_path_buf();
        Ok(Database { data, path })
    }

    fn load_data(path: PathBuf) -> Result<Data, LoadError> {
        Ok(Data {
            #[cfg(feature = "clubs")]
            clubs: Self::load_clubs(path.join("clubs"))?,
            #[cfg(feature = "manager")]
            manager: Self::load_manager(path.join("manager"))?,
            #[cfg(feature = "matches")]
            matches: Self::load_matches(path.join("matches"))?,
        })
    }

    fn get_season(&self, season: Season) -> Option<&Data> {
        self.data.get(&season)
    }
    fn get_season_mut(&mut self, season: Season) -> Option<&mut Data> {
        self.data.get_mut(&season)
    }

    fn get_season_or_insert(&mut self, season: Season) -> Result<&mut Data, std::io::Error> {
        if !self.data.contains_key(&season) {
            let path = self.path.join(&season.to_string());
            create_dir(&path)?;
            assert!(self.data.insert(season, Data::new(&path)?).is_none());
        }

        Ok(self.get_season_mut(season).unwrap())
    }
}

#[cfg(feature = "clubs")]
impl Database {
    fn load_clubs<P: AsRef<Path>>(path: P) -> Result<clubs::Bundesliga, LoadClubsError> {
        clubs::Bundesliga::load(path)
    }

    /// Returns an iterator over all clubs
    pub fn clubs(
        &self,
        season: Season,
        round: SeasonRound,
    ) -> impl Iterator<Item = (&str, &Squad)> {
        self.get_season(season)
            .map(|data| data.clubs.clubs(round))
            .into_iter()
            .flatten()
    }

    /// Returns true if a specific club is contained
    pub fn contains_club(&self, season: Season, round: SeasonRound, name: &str) -> bool {
        self.get_season(season)
            .map(|data| data.clubs.contains(round, name))
            .unwrap_or(false)
    }

    /// Returns access to a specific club
    pub fn get_club(&self, season: Season, round: SeasonRound, name: &str) -> Option<&Squad> {
        self.get_season(season)
            .map(|data| data.clubs.get(round, name))
            .flatten()
    }

    /// Returns a players club
    pub fn get_player_club(
        &self,
        season: Season,
        round: SeasonRound,
        player: &Player,
    ) -> Option<&str> {
        self.get_season(season)
            .map(|data| data.clubs.get_player_club(round, player))
            .flatten()
    }

    /// Inserts a new club into the database
    pub fn insert_club(
        &mut self,
        season: Season,
        round: SeasonRound,
        name: String,
        squad: Squad,
    ) -> Result<(), InsertClubError> {
        self.get_season_or_insert(season)?
            .clubs
            .insert(round, name, squad)
    }

    /// Removes a club from the database
    pub fn remove_club(
        &mut self,
        season: Season,
        round: SeasonRound,
        name: &str,
    ) -> Result<Squad, RemoveClubError> {
        if let Some(data) = self.get_season_mut(season) {
            data.clubs.remove(round, name)
        } else {
            Err(RemoveClubError::NotFound(name.to_string()))
        }
    }
}

#[cfg(feature = "manager")]
impl Database {
    fn load_manager<P: AsRef<Path>>(path: P) -> Result<manager::ManagerList, LoadLeagueError> {
        manager::ManagerList::load(path)
    }

    /// Returns an iterator over all leagues
    pub fn leagues(&self, season: Season) -> impl Iterator<Item = (&String, &ManagerLeague)> {
        self.get_season(season)
            .map(|data| data.manager.leagues())
            .into_iter()
            .flatten()
    }

    /// Returns an iterator over all manager
    pub fn manager(
        &self,
        season: Season,
        league: &str,
        round: SeasonRound,
    ) -> impl Iterator<Item = (&String, &ManagerTeam)> {
        self.get_season(season)
            .map(|data| data.manager.manager(league, round))
            .into_iter()
            .flatten()
    }

    /// Returns true if a specific leage is contained
    pub fn contains_league(&self, season: Season, league: &str) -> bool {
        self.get_season(season)
            .map(|data| data.manager.contains_league(league))
            .unwrap_or(false)
    }

    /// Returns league authentification
    pub fn get_league_authentification(
        &self,
        season: Season,
        league: &str,
    ) -> Option<&LeagueAuthentification> {
        self.get_season(season)
            .map(|data| data.manager.get_league_authentification(league))
            .flatten()
    }

    /// Sets the authentification for a league
    pub fn set_league_authentification(
        &mut self,
        season: Season,
        league: String,
        auth: LeagueAuthentification,
    ) -> Result<(), SetAuthentificationError> {
        self.get_season_mut(season)
            .ok_or_else(|| SetAuthentificationError::LeagueNotFound(league.clone()))?
            .manager
            .set_league_authentification(league, auth)
    }

    /// Returns true if a specific manager is contained
    pub fn contains_manager(
        &self,
        season: Season,
        league: &str,
        round: SeasonRound,
        manager: &str,
    ) -> bool {
        self.get_season(season)
            .map(|data| data.manager.contains_manager(league, round, manager))
            .unwrap_or(false)
    }

    /// Returns access to a specific manager
    pub fn get_manager(
        &self,
        season: Season,
        league: &str,
        round: SeasonRound,
        manager: &str,
    ) -> Option<&ManagerTeam> {
        self.get_season(season)
            .map(|data| data.manager.get(league, round, manager))
            .flatten()
    }

    /// Inserts a new league
    pub fn insert_league(
        &mut self,
        season: Season,
        league: String,
    ) -> Result<(), InsertLeagueError> {
        self.get_season_or_insert(season)?
            .manager
            .insert_league(league)
    }

    /// Inserts a new manager
    ///
    /// The league where the manager will be inserted has to exist already.
    pub fn insert_manager(
        &mut self,
        season: Season,
        league: &str,
        round: SeasonRound,
        manager: String,
        team: ManagerTeam,
    ) -> Result<(), InsertManagerError> {
        self.get_season_mut(season)
            .ok_or_else(|| InsertManagerError::LeagueNotFound(league.to_string()))?
            .manager
            .insert_manager(league, round, manager, team)
    }

    /// Removes a league
    ///
    /// The league has to be empty.
    pub fn remove_league(&mut self, season: Season, league: &str) -> Result<(), RemoveLeagueError> {
        self.get_season_mut(season)
            .ok_or_else(|| RemoveLeagueError::NotFound(league.to_string()))?
            .manager
            .remove_league(league)
    }

    /// Removes a manager
    pub fn remove_manager(
        &mut self,
        season: Season,
        league: &str,
        round: SeasonRound,
        manager: &str,
    ) -> Result<ManagerTeam, RemoveManagerError> {
        self.get_season_mut(season)
            .ok_or_else(|| RemoveManagerError::LeagueNotFound(league.to_string()))?
            .manager
            .remove_manager(league, round, manager)
    }
}

#[cfg(feature = "matches")]
impl Database {
    fn load_matches<P: AsRef<Path>>(path: P) -> Result<matches::MatchList, LoadMatchesError> {
        matches::MatchList::init(path)
    }

    /// Returns an iterator over all matchdays
    pub fn matchdays(
        &self,
        season: Season,
    ) -> impl Iterator<Item = (&Matchday, &MatchdayAssessment)> {
        self.get_season(season)
            .map(|data| data.matches.matchdays())
            .into_iter()
            .flatten()
    }

    /// Return true if a specific club is contained
    pub fn contains_matchday(&self, season: Season, matchday: Matchday) -> bool {
        self.get_season(season)
            .map(|data| data.matches.contains(matchday))
            .unwrap_or(false)
    }

    /// Returns access to a specific matchday assessment
    pub fn get_matchday(&self, season: Season, matchday: Matchday) -> Option<&MatchdayAssessment> {
        self.get_season(season)
            .map(|data| data.matches.get(matchday))
            .flatten()
    }

    /// Inserts a new matchday into the database
    pub fn insert_matchday(
        &mut self,
        season: Season,
        matchday: Matchday,
        assessment: MatchdayAssessment,
    ) -> Result<(), InsertMatchError> {
        self.get_season_or_insert(season)?
            .matches
            .insert(matchday, assessment)
    }

    /// Removes a matchday from the database
    pub fn remove_matchday(
        &mut self,
        season: Season,
        matchday: Matchday,
    ) -> Result<MatchdayAssessment, RemoveMatchError> {
        self.get_season_mut(season)
            .ok_or_else(|| RemoveMatchError::NotFound(matchday))?
            .matches
            .remove(matchday)
    }
}

/// Data load error
#[derive(Error, Debug)]
pub enum LoadError {
    #[cfg(feature = "clubs")]
    #[error("Error while loading club data")]
    ClubsError(#[from] LoadClubsError),
    #[cfg(feature = "manager")]
    #[error("Error while loading league data")]
    LeagueError(#[from] LoadLeagueError),
    #[cfg(feature = "matches")]
    #[error("Error while loading matches data")]
    MatchesError(#[from] LoadMatchesError),
    #[error("Failed to parse season name: {0}")]
    SeasonParseError(#[from] ParseSeasonError),
    #[error("Found duplicate season: {0}")]
    SeasonDuplicate(Season),
    #[error("Filesystem error")]
    FileSystemError(#[from] std::io::Error),
}
