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

use std::fs::create_dir;
use std::path::{Path, PathBuf};

use kicker_game::assessment::MatchdayAssessment;
use kicker_game::manager::{LeagueAuthentification, ManagerLeague, ManagerTeam};
use kicker_game::{Player, Season, SeasonMatchday, SeasonRound, Squad};
use log::info;
use thiserror::Error;

#[cfg(feature = "clubs")]
pub mod clubs;
#[cfg(feature = "manager")]
pub mod manager;
#[cfg(feature = "matches")]
pub mod matches;

/// Database for the kicker manager game
///
/// For more details see the crate documentation
#[derive(Debug)]
pub struct Database {
    #[cfg(feature = "clubs")]
    clubs: clubs::Bundesliga,
    #[cfg(feature = "manager")]
    manager: manager::ManagerList,
    #[cfg(feature = "matches")]
    matches: matches::MatchList,
}

impl Database {
    fn path(base: &Path, dir: &str) -> PathBuf {
        let mut path = base.to_path_buf();
        path.push(dir);
        path
    }

    pub fn init(path: &Path) -> Result<Database, DatabaseError> {
        let directory = path.to_path_buf();

        if !directory.exists() {
            info!(
                "Creating database directory {}",
                directory.to_string_lossy()
            );
            create_dir(&directory)?;
        }

        Ok(Database {
            #[cfg(feature = "clubs")]
            clubs: Self::load_clubs(Self::path(&directory, "clubs"))?,
            #[cfg(feature = "manager")]
            manager: Self::load_manager(Self::path(&directory, "manager"))?,
            #[cfg(feature = "matches")]
            matches: Self::load_matches(Self::path(&directory, "matches"))?,
        })
    }
}

#[cfg(feature = "clubs")]
impl Database {
    fn load_clubs<P: AsRef<Path>>(path: P) -> Result<clubs::Bundesliga, DatabaseError> {
        clubs::Bundesliga::init(path).map_err(|err| DatabaseError::from(ClubsError::from(err)))
    }

    /// Returns an iterator over all clubs
    pub fn clubs(&self) -> impl Iterator<Item = (&str, &Squad)> {
        self.clubs.clubs()
    }

    /// Returns true if a specific club is contained
    pub fn contains_club(&self, name: &str) -> bool {
        self.clubs.contains(name)
    }

    /// Returns access to a specific club
    pub fn get_club(&self, name: &str) -> Option<&Squad> {
        self.clubs.get(name)
    }

    /// Returns a players club
    pub fn get_player_club(&self, player: &Player) -> Option<&str> {
        self.clubs.get_player_club(player)
    }

    /// Inserts a new club into the database
    pub fn insert_club(&mut self, name: String, squad: Squad) -> Result<(), DatabaseError> {
        self.clubs
            .insert(name, squad)
            .map_err(|err| DatabaseError::from(ClubsError::from(err)))
    }

    /// Removes a club from the database
    pub fn remove_club(&mut self, name: &str) -> Result<Squad, DatabaseError> {
        self.clubs
            .remove(name)
            .map_err(|err| DatabaseError::from(ClubsError::from(err)))
    }
}

#[cfg(feature = "manager")]
impl Database {
    fn load_manager<P: AsRef<Path>>(path: P) -> Result<manager::ManagerList, DatabaseError> {
        manager::ManagerList::init(path).map_err(|err| DatabaseError::from(LeagueError::from(err)))
    }

    /// Returns an iterator over all leagues
    pub fn leagues(&self, season: Season) -> impl Iterator<Item = (&String, &ManagerLeague)> {
        self.manager.leagues(season)
    }

    /// Returns an iterator over all manager
    pub fn manager(
        &self,
        season: Season,
        league: &str,
        round: SeasonRound,
    ) -> impl Iterator<Item = (&String, &ManagerTeam)> {
        self.manager.manager(season, league, round)
    }

    /// Returns true if a specific leage is contained
    pub fn contains_league(&self, season: Season, league: &str) -> bool {
        self.manager.contains_league(season, league)
    }

    /// Returns league authentification
    pub fn get_league_authentification(
        &self,
        season: Season,
        league: &str,
    ) -> Option<&LeagueAuthentification> {
        self.manager.get_league_authentification(season, league)
    }

    /// Sets the authentification for a league
    pub fn set_league_authentification(
        &mut self,
        season: Season,
        league: String,
        auth: LeagueAuthentification,
    ) -> Result<(), DatabaseError> {
        self.manager
            .set_league_authentification(season, league, auth)
            .map_err(|err| DatabaseError::from(LeagueError::from(err)))
    }

    /// Returns true if a specific manager is contained
    pub fn contains_manager(
        &self,
        season: Season,
        league: &str,
        round: SeasonRound,
        manager: &str,
    ) -> bool {
        self.manager
            .contains_manager(season, league, round, manager)
    }

    /// Returns access to a specific manager
    pub fn get_manager(
        &self,
        season: Season,
        league: &str,
        round: SeasonRound,
        manager: &str,
    ) -> Option<&ManagerTeam> {
        self.manager.get(season, league, round, manager)
    }

    /// Inserts a new league
    pub fn insert_league(&mut self, season: Season, league: String) -> Result<(), DatabaseError> {
        self.manager
            .insert_league(season, league)
            .map_err(|err| DatabaseError::from(LeagueError::from(err)))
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
    ) -> Result<(), DatabaseError> {
        self.manager
            .insert_manager(season, league, round, manager, team)
            .map_err(|err| DatabaseError::from(LeagueError::from(err)))
    }

    /// Removes a league
    ///
    /// The league has to be empty.
    pub fn remove_league(&mut self, season: Season, league: &str) -> Result<(), DatabaseError> {
        self.manager
            .remove_league(season, league)
            .map_err(|err| DatabaseError::from(LeagueError::from(err)))
    }

    /// Removes a manager
    pub fn remove_manager(
        &mut self,
        season: Season,
        league: &str,
        round: SeasonRound,
        manager: &str,
    ) -> Result<ManagerTeam, DatabaseError> {
        self.manager
            .remove_manager(season, league, round, manager)
            .map_err(|err| DatabaseError::from(LeagueError::from(err)))
    }
}

#[cfg(feature = "matches")]
impl Database {
    fn load_matches<P: AsRef<Path>>(path: P) -> Result<matches::MatchList, DatabaseError> {
        matches::MatchList::init(path).map_err(|err| DatabaseError::from(MatchesError::from(err)))
    }

    /// Returns an iterator over all matchdays
    pub fn matchdays(&self) -> impl Iterator<Item = (&SeasonMatchday, &MatchdayAssessment)> {
        self.matches.matchdays()
    }

    /// Return true if a specific club is contained
    pub fn contains_matchday(&self, matchday: &SeasonMatchday) -> bool {
        self.matches.contains(matchday)
    }

    /// Returns access to a specific matchday assessment
    pub fn get_matchday(&self, matchday: &SeasonMatchday) -> Option<&MatchdayAssessment> {
        self.matches.get(matchday)
    }

    /// Inserts a new matchday into the database
    pub fn insert_matchday(
        &mut self,
        matchday: SeasonMatchday,
        assessment: MatchdayAssessment,
    ) -> Result<(), DatabaseError> {
        self.matches
            .insert(matchday, assessment)
            .map_err(|err| DatabaseError::from(MatchesError::from(err)))
    }

    /// Removes a matchday from the database
    pub fn remove_matchday(
        &mut self,
        matchday: &SeasonMatchday,
    ) -> Result<MatchdayAssessment, DatabaseError> {
        self.matches
            .remove(matchday)
            .map_err(|err| DatabaseError::from(MatchesError::from(err)))
    }
}

/// Database error
#[derive(Error, Debug)]
pub enum DatabaseError {
    #[cfg(feature = "clubs")]
    #[error("Error while handling club data")]
    ClubsError(#[from] ClubsError),
    #[cfg(feature = "manager")]
    #[error("Error while handling league data")]
    LeagueError(#[from] LeagueError),
    #[cfg(feature = "matches")]
    #[error("Error while handling matches data")]
    MatchesError(#[from] MatchesError),
    #[error("Error while performing an IO operation")]
    IoError(#[from] std::io::Error),
}

/// Error while handling club data
#[cfg(feature = "clubs")]
#[derive(Error, Debug)]
pub enum ClubsError {
    #[error("Error while loading clubs information")]
    LoadError(#[from] clubs::LoadClubsError),
    #[error("Error while inserting new club information")]
    InsertError(#[from] clubs::InsertClubError),
    #[error("Error while removing club information")]
    RemoveError(#[from] clubs::RemoveClubError),
}

/// Error while handling league data
#[cfg(feature = "manager")]
#[derive(Error, Debug)]
pub enum LeagueError {
    #[error("Error while loading league information")]
    LoadError(#[from] manager::LoadLeagueError),
    #[error("Error while setting a league authentification")]
    SetAuthentificationError(#[from] manager::SetAuthentificationError),
    #[error("Error while inserting a new manager league")]
    InsertLeagueError(#[from] manager::InsertLeagueError),
    #[error("Error while removing a manager league")]
    RemoveLeagueError(#[from] manager::RemoveLeagueError),
    #[error("Error while inserting new manager information")]
    InsertManagerError(#[from] manager::InsertManagerError),
    #[error("Error while removing manager information")]
    RemoveManagerError(#[from] manager::RemoveManagerError),
}

/// Error while handling matches data
#[cfg(feature = "matches")]
#[derive(Error, Debug)]
pub enum MatchesError {
    #[error("Error while loading matchday information")]
    LoadError(#[from] matches::LoadMatchesError),
    #[error("Error while inserting new matchday information")]
    InsertError(#[from] matches::InsertMatchError),
    #[error("Error while removing matchday information")]
    RemoveError(#[from] matches::RemoveMatchError),
}
