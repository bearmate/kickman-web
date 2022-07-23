use std::hash::Hasher;

use kicker_database::Database;
use kicker_game::assessment::MatchdayAssessment;
use kicker_game::manager::{LeagueAuthentification, ManagerTeam};
use kicker_game::{Matchday, Season, SeasonMatchday, SeasonRound, Squad};
use kicker_server_api::{
    GetClubResponse, GetIndexResponse, GetManagerResponse, GetMatchdayResponse,
    IndexClubIdentifier, IndexManagerIdentifier, IndexMatchdayIdentifier,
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
        let mut hasher = crc32fast::Hasher::new();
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
            data.manager(season, league, round)
                .map(move |(manager, team)| IndexManagerIdentifier {
                    league: league.to_string(),
                    season,
                    round,
                    manager: manager.to_string(),
                    hash: team.hash(),
                })
        };

        let leagues = data.leagues(season).map(|(s, _)| s.clone()).collect();

        let manager = data
            .leagues(season)
            .map(|(league, _)| {
                get_round(league, SeasonRound::First).chain(get_round(league, SeasonRound::Second))
            })
            .flatten()
            .collect();

        let matchdays = data
            .matchdays(season)
            .map(|(&matchday, assessment)| IndexMatchdayIdentifier {
                matchday: SeasonMatchday { season, matchday },
                hash: assessment.hash(),
            })
            .collect();

        let clubs = data
            .clubs(season, SeasonRound::First)
            .map(|(club, squad)| IndexClubIdentifier {
                season,
                round: SeasonRound::First,
                club: club.to_string(),
                hash: squad.hash(),
            })
            .chain(
                data.clubs(season, SeasonRound::Second)
                    .map(|(club, squad)| IndexClubIdentifier {
                        season,
                        round: SeasonRound::Second,
                        club: club.to_string(),
                        hash: squad.hash(),
                    }),
            )
            .collect();

        GetIndexResponse {
            leagues,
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
            .get_manager(season, league, round, manager)
            .map(|team| GetManagerResponse {
                league: league.to_string(),
                season,
                round,
                manager: manager.to_string(),
                team: team.clone(),
            })
    }

    pub fn api_matchday(&self, season: Season, matchday: Matchday) -> Option<GetMatchdayResponse> {
        self.data()
            .get_matchday(season, matchday)
            .map(|assessment| GetMatchdayResponse {
                matchday: SeasonMatchday { season, matchday },
                assessment: assessment.clone(),
            })
    }

    pub fn api_club(
        &self,
        season: Season,
        round: SeasonRound,
        club: String,
    ) -> Option<GetClubResponse> {
        self.data()
            .get_club(season, round, &club)
            .map(|squad| GetClubResponse {
                club,
                squad: squad.clone(),
            })
    }
}

impl Server {
    pub fn api_add_league(&self, season: &Season, league: &String) -> Result<(), ApiError> {
        let mut data = self.data();

        if data.contains_league(*season, league) {
            return Err(ApiError::AlreadyExists);
        }

        data.insert_league(*season, league.clone())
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

        if !data.contains_league(*season, league) {
            return Err(ApiError::NotFound);
        }

        let auth = LeagueAuthentification {
            username: username.clone(),
            password: password.clone(),
        };
        data.set_league_authentification(*season, league.clone(), auth)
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

        if data.contains_manager(*season, league, *round, manager) {
            return Err(ApiError::AlreadyExists);
        }

        data.insert_manager(*season, &league, *round, manager.clone(), team.clone())
            .map_err(|_| ApiError::DatabaseError)
    }

    pub fn api_add_matchday(
        &self,
        matchday: &SeasonMatchday,
        assessment: &MatchdayAssessment,
    ) -> Result<(), ApiError> {
        let mut data = self.data();

        if data.contains_matchday(matchday.season, matchday.matchday) {
            return Err(ApiError::AlreadyExists);
        }

        data.insert_matchday(matchday.season, matchday.matchday, assessment.clone())
            .map_err(|_| ApiError::DatabaseError)
    }

    pub fn api_add_club(
        &self,
        season: Season,
        round: SeasonRound,
        club: &str,
        squad: &Squad,
    ) -> Result<(), ApiError> {
        let mut data = self.data();

        if data.contains_club(season, round, club) {
            return Err(ApiError::AlreadyExists);
        }

        data.insert_club(season, round, club.to_string(), squad.clone())
            .map_err(|_| ApiError::DatabaseError)
    }
}

impl Server {
    pub fn api_remove_league(&self, season: &Season, league: &String) -> Result<(), ApiError> {
        let mut data = self.data();

        if !data.contains_league(*season, league) {
            return Err(ApiError::NotFound);
        }

        data.remove_league(*season, league)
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

        if !data.contains_manager(*season, league, *round, manager) {
            return Err(ApiError::NotFound);
        }

        let _ = data
            .remove_manager(*season, league, *round, manager)
            .map_err(|_| ApiError::DatabaseError)?;
        Ok(())
    }

    pub fn api_remove_matchday(&self, matchday: &SeasonMatchday) -> Result<(), ApiError> {
        let mut data = self.data();

        if !data.contains_matchday(matchday.season, matchday.matchday) {
            return Err(ApiError::NotFound);
        }

        let _ = data
            .remove_matchday(matchday.season, matchday.matchday)
            .map_err(|_| ApiError::DatabaseError)?;
        Ok(())
    }

    pub fn api_remove_club(
        &self,
        season: Season,
        round: SeasonRound,
        club: &str,
    ) -> Result<(), ApiError> {
        let mut data = self.data();

        if !data.contains_club(season, round, club) {
            return Err(ApiError::NotFound);
        }

        let _ = data
            .remove_club(season, round, club)
            .map_err(|_| ApiError::DatabaseError)?;
        Ok(())
    }
}
