use std::path::Path;
use std::sync::{Arc, Mutex};

use kicker_database::Database;
use kicker_game::{Matchday, Season};
use kicker_statistics::StatsProvider;
use rocket::form::Form;
use rocket::http::CookieJar;
use rocket::request::FlashMessage;
use rocket::response::{Flash, Redirect};
use rocket_dyn_templates::Template;

pub use self::login::{Access, Login};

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
}
