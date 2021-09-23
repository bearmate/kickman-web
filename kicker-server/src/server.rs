use std::path::Path;
use std::sync::{Arc, Mutex};

use kicker_database::Database;
use kicker_game::{Matchday, Season};
use kicker_statistics::StatsProvider;
use once_cell::sync::OnceCell;
use rocket::Route;
use rocket_dyn_templates::Template;

use crate::auth;

mod league;
mod manager;

static SERVER: OnceCell<Server> = OnceCell::new();

pub fn initialize() {
    let server = Server::initialize().expect("Failed to initialize server");
    SERVER.set(server).unwrap();
}

#[get("/", rank = 1)]
fn get_index(_access: auth::Access) -> Option<Template> {
    SERVER.get().expect("Server is not initialized").index()
}

#[get("/favicon.ico", rank = 1)]
fn get_favicon_ico() -> Option<String> {
    None
}

#[get("/<matchday>", rank = 3)]
fn get_matchday(matchday: u8, _access: auth::Access) -> Option<Template> {
    SERVER
        .get()
        .expect("Server is not initialized")
        .matchday(matchday)
}

#[get("/<manager>", rank = 4)]
fn get_manager(manager: &str, _access: auth::Access) -> Option<Template> {
    SERVER
        .get()
        .expect("Server is not initialized")
        .manager(&manager.replace("_", " "))
}

#[get("/<manager>/<matchday>", rank = 3)]
fn get_manager_matchday(manager: &str, matchday: u8, _access: auth::Access) -> Option<Template> {
    SERVER
        .get()
        .expect("Server is not initialized")
        .manager_matchday(&manager.replace("_", " "), matchday)
}

pub fn routes() -> Vec<Route> {
    routes![
        get_index,
        get_favicon_ico,
        get_matchday,
        get_manager,
        get_manager_matchday
    ]
}

#[derive(Debug)]
struct Server {
    database: Arc<Mutex<Database>>,
}

impl Server {
    fn initialize() -> Result<Server, Box<dyn std::error::Error>> {
        let database = Arc::new(Mutex::new(Database::init(&Path::new("./data"))?));

        Ok(Server { database })
    }

    fn statistics(&self) -> StatsProvider {
        StatsProvider::new(self.database.clone())
    }

    fn season(&self) -> Season {
        Season::current()
    }

    fn matchdays(&self) -> (Vec<Matchday>, Option<Matchday>) {
        let mut matchdays: Vec<_> = self
            .database
            .lock()
            .expect("Failed to lock database to query matchdays")
            .matchdays()
            .map(|md| md.0.matchday)
            .collect();

        matchdays.sort();

        let current_matchday = matchdays.last().cloned();
        (matchdays, current_matchday)
    }
}
