use std::io::Read;
use std::path::Path;
use std::sync::{Arc, Mutex};

use kicker_database::Database;
use kicker_game::{Matchday, Season, SeasonRound};
use kicker_server_api::{
    AddAuthentificationRequest, AddClubRequest, AddLeagueRequest, AddManagerRequest,
    AddMatchdayRequest, GetClubResponse, GetIndexResponse, GetManagerResponse, GetMatchdayResponse,
    RemoveClubRequest, RemoveLeagueRequest, RemoveManagerRequest, RemoveMatchdayRequest,
};
use kicker_statistics::StatsProvider;
use rocket::form::Form;
use rocket::http::CookieJar;
use rocket::request::FlashMessage;
use rocket::response::{Flash, Redirect};
use rocket_dyn_templates::Template;
use serde::{Deserialize, Serialize};

pub use self::api::ApiError;
pub use self::login::{Access, AdminAccess, Login};

mod api;
mod league;
mod login;
mod manager;
mod season;

#[derive(Debug, Serialize, Deserialize)]
pub struct ServerConfig {
    pub admin: AdminConfig,
    pub data: DataConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdminConfig {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DataConfig {
    pub path: String,
}

impl ServerConfig {
    pub fn from_str(s: &str) -> Result<ServerConfig, toml::de::Error> {
        toml::from_str(s)
    }
}

#[derive(Debug)]
pub struct Server {
    database: Arc<Mutex<Database>>,
    config: ServerConfig,
}

impl Server {
    pub fn initialize() -> Result<Server, Box<dyn std::error::Error>> {
        let mut config_file = std::fs::File::open("kicker-server-config.toml")
            .expect("Failed to find configuration file.");
        let mut config = String::new();
        config_file
            .read_to_string(&mut config)
            .expect("Failed to read config file");

        let config = ServerConfig::from_str(&config).expect("Invalid config file");

        let database = Arc::new(Mutex::new(Database::init(&Path::new(&config.data.path))?));

        Ok(Server { database, config })
    }

    pub fn requires_authentification(&self, season: Season, league: &str) -> bool {
        self.database
            .lock()
            .expect("Failed to lock database for authentification check")
            .get_league_authentification(season, league)
            .is_some()
    }

    pub fn get_home(&self, season: Season, access: Access) -> Option<String> {
        let database = self
            .database
            .lock()
            .expect("Failed to lock database for search for home");

        let mut iter = database.leagues(season).filter_map(|(name, league)| {
            (access.check(season, name) || league.authentification.is_none()).then(|| name)
        });

        let league = iter.next()?;
        iter.next().is_none().then(|| league.clone())
    }

    fn statistics(&self) -> StatsProvider {
        StatsProvider::new(self.database.clone())
    }

    fn matchdays(&self, season: Season) -> Vec<Matchday> {
        let mut matchdays: Vec<_> = self
            .database
            .lock()
            .expect("Failed to lock database to query matchdays")
            .matchdays(season)
            .map(|(&md, _)| md)
            .collect();

        matchdays.sort();
        matchdays
    }
}

/// get routes of the server
impl Server {
    pub fn get_login(
        &self,
        season: Season,
        league: String,
        flash: Option<FlashMessage>,
    ) -> Option<Template> {
        self.login(league, season, flash)
    }

    pub fn get_season(&self, season: Season) -> Option<Template> {
        self.season(season)
    }

    pub fn get_league(&self, season: Season, league: String) -> Option<Template> {
        self.league(league, season)
    }

    pub fn get_matchday(
        &self,
        season: Season,
        league: String,
        matchday: Matchday,
    ) -> Option<Template> {
        self.matchday(league, season, matchday)
    }

    pub fn get_manager(&self, season: Season, league: String, manager: String) -> Option<Template> {
        self.manager(league, season, manager)
    }

    pub fn get_manager_matchday(
        &self,
        season: Season,
        league: String,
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

    pub fn api_get_club(
        &self,
        season: Season,
        round: SeasonRound,
        club: String,
    ) -> Option<GetClubResponse> {
        self.api_club(season, round, club)
    }
}

/// post routes of the server
impl Server {
    pub fn post_login(
        &self,
        season: Season,
        league: String,
        cookies: &CookieJar,
        login: Form<Login>,
    ) -> Result<Redirect, Flash<Redirect>> {
        self.do_login(league, season, cookies, login)
    }

    pub fn api_post_league(&self, league: &AddLeagueRequest) -> Result<(), ApiError> {
        self.api_add_league(&league.season, &league.league)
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

    pub fn api_post_club(&self, club: &AddClubRequest) -> Result<(), ApiError> {
        let AddClubRequest {
            season,
            round,
            club,
            squad,
        } = club;

        self.api_add_club(*season, *round, club, squad)
    }
}

/// delete routes of the server
impl Server {
    pub fn api_delete_league(&self, league: &RemoveLeagueRequest) -> Result<(), ApiError> {
        self.api_remove_league(&league.season, &league.league)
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

    pub fn api_delete_club(&self, club: &RemoveClubRequest) -> Result<(), ApiError> {
        let RemoveClubRequest {
            season,
            round,
            club,
        } = club;
        self.api_remove_club(*season, *round, club)
    }
}
