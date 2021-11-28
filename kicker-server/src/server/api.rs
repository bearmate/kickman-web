use std::hash::Hasher;

use kicker_database::Database;
use kicker_game::assessment::MatchdayAssessment;
use kicker_game::manager::{LeagueAuthentification, ManagerTeam};
use kicker_game::{Matchday, Season, SeasonMatchday, SeasonRound};
use kicker_server_api::{
    GetIndexResponse, GetManagerResponse, GetMatchdayResponse, IndexClubIdentifier,
    IndexManagerIdentifier, IndexMatchdayIdentifier,
};

#[derive(Debug)]
pub enum ApiError {
    MissingAuthentification,
    InvalidAuthentification,
    NotFound,
    AlreadyExists,
    DatabaseError,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

use super::Server;

trait ServerHash {
    fn hash(&self) -> String;
}

impl<T> ServerHash for T
where
    T: std::hash::Hash,
{
    fn hash(&self) -> String {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        std::hash::Hash::hash(self, &mut hasher);
        hasher.finish().to_string()
    }
}

impl Server {
    fn data(&self) -> std::sync::MutexGuard<'_, Database> {
        self.database.lock().expect("Failed to lock database")
    }
}

impl Server {
    pub fn api_index(&self, season: Season) -> GetIndexResponse {
        let data = self.data();

        let get_round = |league, round| {
            data.manager(league, season, round)
                .map(move |(manager, team)| IndexManagerIdentifier {
                    league: league.to_string(),
                    season,
                    round,
                    manager: manager.to_string(),
                    hash: team.hash(),
                })
        };

        let manager = data
            .leagues()
            .map(|league| {
                get_round(league, SeasonRound::First).chain(get_round(league, SeasonRound::Second))
            })
            .flatten()
            .collect();

        let matchdays = data
            .matchdays()
            .filter_map(|(matchday, assessment)| {
                (matchday.season == season).then(|| IndexMatchdayIdentifier {
                    matchday: matchday.clone(),
                    hash: assessment.hash(),
                })
            })
            .collect();

        let clubs = data
            .clubs()
            .map(|(club, squad)| IndexClubIdentifier {
                club: club.to_string(),
                hash: squad.hash(),
            })
            .collect();

        GetIndexResponse {
            manager,
            matchdays,
            clubs,
        }
    }

    pub fn api_manager(
        &self,
        league: &str,
        season: Season,
        round: SeasonRound,
        manager: &str,
    ) -> Option<GetManagerResponse> {
        self.data()
            .get_manager(league, season, round, manager)
            .map(|team| GetManagerResponse {
                league: league.to_string(),
                season,
                round,
                manager: manager.to_string(),
                team: team.clone(),
            })
    }

    pub fn api_matchday(&self, season: Season, matchday: Matchday) -> Option<GetMatchdayResponse> {
        let matchday = SeasonMatchday { season, matchday };
        self.data()
            .get_matchday(&matchday)
            .map(|assessment| GetMatchdayResponse {
                matchday,
                assessment: assessment.clone(),
            })
    }
}

impl Server {
    pub fn api_add_league(&self, league: &String) -> Result<(), ApiError> {
        let mut data = self.data();

        if data.contains_league(league) {
            return Err(ApiError::AlreadyExists);
        }

        data.insert_league(league.clone())
            .map_err(|_| ApiError::DatabaseError)
    }

    pub fn api_add_authentification(
        &self,
        league: &String,
        season: &Season,
        username: &String,
        password: &String,
    ) -> Result<(), ApiError> {
        let mut data = self.data();

        if !data.contains_league(league) {
            return Err(ApiError::NotFound);
        }

        if data.get_league_authentification(league, *season).is_some() {
            return Err(ApiError::AlreadyExists);
        }

        let auth = LeagueAuthentification {
            username: username.clone(),
            password: password.clone(),
        };
        data.set_league_authentification(league.clone(), *season, auth)
            .map_err(|_| ApiError::DatabaseError)
    }

    pub fn api_add_manager(
        &self,
        league: &String,
        season: &Season,
        round: &SeasonRound,
        manager: &String,
        team: &ManagerTeam,
    ) -> Result<(), ApiError> {
        let mut data = self.data();

        if data.contains_manager(league, *season, *round, manager) {
            return Err(ApiError::AlreadyExists);
        }

        data.insert_manager(&league, *season, *round, manager.clone(), team.clone())
            .map_err(|_| ApiError::DatabaseError)
    }

    pub fn api_add_matchday(
        &self,
        matchday: &SeasonMatchday,
        assessment: &MatchdayAssessment,
    ) -> Result<(), ApiError> {
        let mut data = self.data();

        if data.contains_matchday(&matchday) {
            return Err(ApiError::AlreadyExists);
        }

        data.insert_matchday(matchday.clone(), assessment.clone())
            .map_err(|_| ApiError::DatabaseError)
    }
}

impl Server {
    pub fn api_remove_league(&self, league: &String) -> Result<(), ApiError> {
        let mut data = self.data();

        if !data.contains_league(league) {
            return Err(ApiError::NotFound);
        }

        data.remove_league(league)
            .map_err(|_| ApiError::DatabaseError)
    }

    pub fn api_remove_manager(
        &self,
        league: &String,
        season: &Season,
        round: &SeasonRound,
        manager: &String,
    ) -> Result<(), ApiError> {
        let mut data = self.data();

        if !data.contains_manager(league, *season, *round, manager) {
            return Err(ApiError::NotFound);
        }

        let _ = data
            .remove_manager(league, *season, *round, manager)
            .map_err(|_| ApiError::DatabaseError)?;
        Ok(())
    }

    pub fn api_remove_matchday(&self, matchday: &SeasonMatchday) -> Result<(), ApiError> {
        let mut data = self.data();

        if !data.contains_matchday(matchday) {
            return Err(ApiError::NotFound);
        }

        let _ = data
            .remove_matchday(matchday)
            .map_err(|_| ApiError::DatabaseError)?;
        Ok(())
    }
}
