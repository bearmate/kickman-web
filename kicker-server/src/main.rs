use kicker_game::Season;
use rocket::form::Form;
use rocket::http::CookieJar;
use rocket::request::FlashMessage;
use rocket::response::{Flash, Redirect};
use rocket::serde::json::Json;
use rocket::{uri, State};
use rocket_dyn_templates::Template;
use server::{Access, AdminAccess, Login, Server};

#[macro_use]
extern crate rocket;

mod server;

#[derive(Debug, Responder)]
pub enum Response {
    Redirect(Redirect),
    Template(Template),
}

impl From<Redirect> for Response {
    fn from(redirect: Redirect) -> Self {
        Response::Redirect(redirect)
    }
}

impl From<Template> for Response {
    fn from(template: Template) -> Self {
        Response::Template(template)
    }
}

#[launch]
fn rocket() -> _ {
    rocket::build()
        .manage(Server::initialize().expect("Failed to load server"))
        .attach(Template::fairing())
        .mount(
            "/",
            routes![
                get_league_without_season,
                get_anything_without_authentification,
                get_login_with_access,
                get_login_without_access,
                get_league_season,
                get_league_season_matchday,
                get_league_season_manager,
                get_league_season_manager_matchday,
                post_login,
                api::get_index,
                api::get_manager,
                api::get_matchday,
                api::post_league,
                api::post_authentification,
                api::post_manager,
                api::post_matchday,
                api::delete_league,
                api::delete_manager,
                api::delete_matchday,
            ],
        )
}

fn redirect_to_login(league: &str, season: Season) -> Option<Response> {
    let season = season.to_string();
    Some(Redirect::to(format!("/{}/{}/login", league, season)).into())
}

#[get("/<league>/<season>/login", rank = 1)]
fn get_login_with_access(
    server: &State<Server>,
    league: String,
    season: &str,
    access: Access,
    flash: Option<FlashMessage>,
) -> Option<Response> {
    if !access.check(&league, season.parse().ok()?) {
        get_login_without_access(server, league, season, flash)
    } else {
        Some(Redirect::to(uri!(get_league_season(league, season))).into())
    }
}

#[get("/<league>/<season>/login", rank = 2)]
fn get_login_without_access(
    server: &State<Server>,
    league: String,
    season: &str,
    flash: Option<FlashMessage>,
) -> Option<Response> {
    let season = season.parse().ok()?;

    server
        .get_login(league, season, flash)
        .map(|response| response.into())
}

#[get("/<league>/<season>")]
fn get_league_season(
    server: &State<Server>,
    league: String,
    season: &str,
    access: Access,
) -> Option<Response> {
    let season = season.parse().ok()?;

    if !access.check(&league, season) {
        return redirect_to_login(&league, season);
    }

    server
        .get_league(league, season)
        .map(|response| response.into())
}

#[get("/<league>/<season>/<matchday>", rank = 3)]
fn get_league_season_matchday(
    server: &State<Server>,
    league: String,
    season: &str,
    matchday: &str,
    access: Access,
) -> Option<Response> {
    let matchday = match matchday.parse() {
        Ok(matchday) => matchday,
        Err(_) => return get_league_season_manager(server, league, season, matchday, access),
    };

    let season = season.parse().ok()?;

    if !access.check(&league, season) {
        return redirect_to_login(&league, season);
    }

    server
        .get_matchday(league, season, matchday)
        .map(|response| response.into())
}

#[get("/<league>/<season>/<manager>", rank = 4)]
fn get_league_season_manager(
    server: &State<Server>,
    league: String,
    season: &str,
    manager: &str,
    access: Access,
) -> Option<Response> {
    let season = season.parse().ok()?;
    let manager = manager.replace("_", " ");

    if !access.check(&league, season) {
        return redirect_to_login(&league, season);
    }

    server
        .get_manager(league, season, manager)
        .map(|response| response.into())
}

#[get("/<league>/<season>/<manager>/<matchday>")]
fn get_league_season_manager_matchday(
    server: &State<Server>,
    league: String,
    season: &str,
    manager: &str,
    matchday: &str,
    access: Access,
) -> Option<Response> {
    let season = season.parse().ok()?;
    let manager = manager.replace("_", " ");
    let matchday = matchday.parse().ok()?;

    if !access.check(&league, season) {
        return redirect_to_login(&league, season);
    }

    server
        .get_manager_matchday(league, season, manager, matchday)
        .map(|response| response.into())
}

#[get("/<league>/<season>/<_..>", rank = 100)]
fn get_anything_without_authentification(league: &str, season: &str) -> Option<Response> {
    let season = season.parse().ok()?;
    redirect_to_login(league, season)
}

#[get("/<league>")]
fn get_league_without_season(league: String) -> Redirect {
    let season = Season::current().to_string();
    Redirect::to(uri!(get_league_season(league, season)))
}

#[post("/<league>/<season>/login", data = "<login>")]
fn post_login(
    server: &State<Server>,
    league: String,
    season: &str,
    cookies: &CookieJar,
    login: Form<Login>,
) -> Option<Result<Redirect, Flash<Redirect>>> {
    let season = season.parse().ok()?;

    Some(server.post_login(league, season, cookies, login))
}

mod api {
    use kicker_game::{Matchday, SeasonRound};
    use kicker_server_api::{
        AddAuthentificationRequest, AddLeagueRequest, AddManagerRequest, AddMatchdayRequest,
        GetIndexResponse, GetManagerResponse, GetMatchdayResponse, RemoveLeagueRequest,
        RemoveManagerRequest, RemoveMatchdayRequest,
    };

    use super::*;

    #[get("/api/index/<season>")]
    pub fn get_index(
        server: &State<Server>,
        season: &str,
        _access: AdminAccess,
    ) -> Option<Json<GetIndexResponse>> {
        let season = season.parse().ok()?;

        server.api_get_index(season).map(|response| response.into())
    }

    #[get("/api/manager/<league>/<season>/<round>/<manager>")]
    pub fn get_manager(
        server: &State<Server>,
        league: &str,
        season: &str,
        round: &str,
        manager: &str,
        _access: AdminAccess,
    ) -> Option<Json<GetManagerResponse>> {
        let season: Season = season.parse().ok()?;
        let round: SeasonRound = round.parse().ok()?;

        server
            .api_get_manager(league, season, round, manager)
            .map(|response| response.into())
    }

    #[get("/api/matchday/<season>/<matchday>")]
    pub fn get_matchday(
        server: &State<Server>,
        season: &str,
        matchday: &str,
        _access: AdminAccess,
    ) -> Option<Json<GetMatchdayResponse>> {
        let season: Season = season.parse().ok()?;
        let matchday: Matchday = matchday.parse().ok()?;

        server
            .api_get_matchday(season, matchday)
            .map(|response| response.into())
    }

    #[post("/api/league", data = "<league>")]
    pub fn post_league(
        server: &State<Server>,
        league: Json<AddLeagueRequest>,
        _access: AdminAccess,
    ) -> Result<(), String> {
        server
            .api_post_league(&*league)
            .map_err(|err| err.to_string())
    }

    #[post("/api/auth", data = "<auth>")]
    pub fn post_authentification(
        server: &State<Server>,
        auth: Json<AddAuthentificationRequest>,
        _access: AdminAccess,
    ) -> Result<(), String> {
        server
            .api_post_authentification(&*auth)
            .map_err(|err| err.to_string())
    }

    #[post("/api/manager", data = "<manager>")]
    pub fn post_manager(
        server: &State<Server>,
        manager: Json<AddManagerRequest>,
        _access: AdminAccess,
    ) -> Result<(), String> {
        server
            .api_post_manager(&*manager)
            .map_err(|err| err.to_string())
    }

    #[post("/api/matchday", data = "<matchday>")]
    pub fn post_matchday(
        server: &State<Server>,
        matchday: Json<AddMatchdayRequest>,
        _access: AdminAccess,
    ) -> Result<(), String> {
        server
            .api_post_matchday(&*matchday)
            .map_err(|err| err.to_string())
    }

    #[delete("/api/league", data = "<league>")]
    pub fn delete_league(
        server: &State<Server>,
        league: Json<RemoveLeagueRequest>,
        _access: AdminAccess,
    ) -> Result<(), String> {
        server
            .api_delete_league(&*league)
            .map_err(|err| err.to_string())
    }

    #[delete("/api/manager", data = "<manager>")]
    pub fn delete_manager(
        server: &State<Server>,
        manager: Json<RemoveManagerRequest>,
        _access: AdminAccess,
    ) -> Result<(), String> {
        server
            .api_delete_manager(&*manager)
            .map_err(|err| err.to_string())
    }

    #[delete("/api/matchday", data = "<matchday>")]
    pub fn delete_matchday(
        server: &State<Server>,
        matchday: Json<RemoveMatchdayRequest>,
        _access: AdminAccess,
    ) -> Result<(), String> {
        server
            .api_delete_matchday(&*matchday)
            .map_err(|err| err.to_string())
    }
}
