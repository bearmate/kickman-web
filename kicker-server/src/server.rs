use std::path::Path;
use std::sync::{Arc, Mutex};

use kicker_database::Database;
use kicker_game::{Matchday, Season, SeasonRound};
use kicker_server_api::{
    AddAuthentificationRequest, AddLeagueRequest, AddManagerRequest, AddMatchdayRequest,
    GetIndexResponse, GetManagerResponse, GetMatchdayResponse, RemoveLeagueRequest,
    RemoveManagerRequest, RemoveMatchdayRequest,
};
use kicker_statistics::StatsProvider;
use rocket::form::Form;
use rocket::http::CookieJar;
use rocket::request::FlashMessage;
use rocket::response::{Flash, Redirect};
use rocket_dyn_templates::Template;

pub use self::api::ApiError;
pub use self::login::{Access, AdminAccess, Login};

mod api;
mod league;
mod login;
mod manager;

#[derive(Debug)]
pub struct Server {
    database: Arc<Mutex<Database>>,
}

impl Server {
    pub fn initialize() -> Result<Server, Box<dyn std::error::Error>> {
        let database = Arc::new(Mutex::new(Database::init(&Path::new("./data"))?));

        Ok(Server { database })
    }

    fn statistics(&self) -> StatsProvider {
        StatsProvider::new(self.database.clone())
    }

    fn matchdays(&self, season: Season) -> Vec<Matchday> {
        let mut matchdays: Vec<_> = self
            .database
            .lock()
            .expect("Failed to lock database to query matchdays")
            .matchdays()
            .filter_map(|md| (md.0.season == season).then(|| md.0.matchday))
            .collect();

        matchdays.sort();
        matchdays
    }
}

/// get routes of the server
impl Server {
    pub fn get_login(
        &self,
        league: String,
        season: Season,
        flash: Option<FlashMessage>,
    ) -> Option<Template> {
        self.login(league, season, flash)
    }

    pub fn get_league(&self, league: String, season: Season) -> Option<Template> {
        self.league(league, season)
    }

    pub fn get_matchday(
        &self,
        league: String,
        season: Season,
        matchday: Matchday,
    ) -> Option<Template> {
        self.matchday(league, season, matchday)
    }

    pub fn get_manager(&self, league: String, season: Season, manager: String) -> Option<Template> {
        self.manager(league, season, manager)
    }

    pub fn get_manager_matchday(
        &self,
        league: String,
        season: Season,
        manager: String,
        matchday: Matchday,
    ) -> Option<Template> {
        self.manager_matchday(league, season, manager, matchday)
    }

    pub fn api_get_index(&self, season: Season) -> Option<GetIndexResponse> {
        Some(self.api_index(season))
    }

    pub fn api_get_manager(
        &self,
        league: &str,
        season: Season,
        round: SeasonRound,
        manager: &str,
    ) -> Option<GetManagerResponse> {
        self.api_manager(league, season, round, manager)
    }

    pub fn api_get_matchday(
        &self,
        season: Season,
        matchday: Matchday,
    ) -> Option<GetMatchdayResponse> {
        self.api_matchday(season, matchday)
    }
}

/// post routes of the server
impl Server {
    pub fn post_login(
        &self,
        league: String,
        season: Season,
        cookies: &CookieJar,
        login: Form<Login>,
    ) -> Result<Redirect, Flash<Redirect>> {
        self.do_login(league, season, cookies, login)
    }

    pub fn api_post_league(&self, league: &AddLeagueRequest) -> Result<(), ApiError> {
        self.api_add_league(&league.league)
    }

    pub fn api_post_authentification(
        &self,
        auth: &AddAuthentificationRequest,
    ) -> Result<(), ApiError> {
        let AddAuthentificationRequest {
            league,
            season,
            username,
            password,
        } = auth;

        self.api_add_authentification(league, season, username, password)
    }

    pub fn api_post_manager(&self, manager: &AddManagerRequest) -> Result<(), ApiError> {
        let AddManagerRequest {
            league,
            season,
            round,
            manager,
            team,
        } = manager;

        self.api_add_manager(league, season, round, manager, team)
    }

    pub fn api_post_matchday(&self, matchday: &AddMatchdayRequest) -> Result<(), ApiError> {
        let AddMatchdayRequest {
            matchday,
            assessment,
        } = matchday;

        self.api_add_matchday(matchday, assessment)
    }
}

/// delete routes of the server
impl Server {
    pub fn api_delete_league(&self, league: &RemoveLeagueRequest) -> Result<(), ApiError> {
        self.api_remove_league(&league.league)
    }

    pub fn api_delete_manager(&self, manager: &RemoveManagerRequest) -> Result<(), ApiError> {
        let RemoveManagerRequest {
            league,
            season,
            round,
            manager,
        } = manager;

        self.api_remove_manager(league, season, round, manager)
    }

    pub fn api_delete_matchday(&self, matchday: &RemoveMatchdayRequest) -> Result<(), ApiError> {
        self.api_remove_matchday(&matchday.matchday)
    }
}
