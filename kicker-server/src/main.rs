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
                get_home,
                get_league_or_season,
                get_login_with_access,
                get_login_without_access,
                get_season_league,
                get_season_league_matchday,
                get_season_league_manager,
                get_season_league_manager_matchday,
                post_login,
                api::get_index,
                api::get_manager,
                api::get_matchday,
                api::get_club,
                api::post_league,
                api::post_authentification,
                api::post_manager,
                api::post_matchday,
                api::post_club,
                api::delete_league,
                api::delete_manager,
                api::delete_matchday,
                api::delete_club,
                api::shutdown,
            ],
        )
}

fn redirect_to_login(season: Season, league: &str) -> Option<Response> {
    let season = season.to_string();
    Some(Redirect::to(format!("/{}/{}/login", season, league)).into())
}

#[get("/")]
fn get_home(server: &State<Server>, access: Access) -> Redirect {
    let season = Season::current();
    if let Some(league) = server.get_home(season, access) {
        Redirect::to(uri!(get_season_league(season.to_string(), league)))
    } else {
        Redirect::to(uri!(get_league_or_season(season.to_string())))
    }
}

#[get("/<season>/<league>/login", rank = 1)]
fn get_login_with_access(
    server: &State<Server>,
    season: &str,
    league: String,
    access: Access,
    flash: Option<FlashMessage>,
) -> Option<Response> {
    let season = season.parse().ok()?;

    if server.requires_authentification(season, &league) && !access.check(season, &league) {
        get_login_without_access(server, &season.to_string(), league, flash)
    } else {
        Some(Redirect::to(uri!(get_season_league(&season.to_string(), league))).into())
    }
}

#[get("/<season>/<league>/login", rank = 2)]
fn get_login_without_access(
    server: &State<Server>,
    season: &str,
    league: String,
    flash: Option<FlashMessage>,
) -> Option<Response> {
    let season = season.parse().ok()?;

    server
        .get_login(season, league, flash)
        .map(|response| response.into())
}

#[get("/<season>/<league>")]
fn get_season_league(
    server: &State<Server>,
    season: &str,
    league: String,
    access: Access,
) -> Option<Response> {
    let season = season.parse().ok()?;

    if server.requires_authentification(season, &league) && !access.check(season, &league) {
        return redirect_to_login(season, &league);
    }

    server
        .get_league(season, league)
        .map(|response| response.into())
}

#[get("/<season>/<league>/<matchday>", rank = 3)]
fn get_season_league_matchday(
    server: &State<Server>,
    season: &str,
    league: String,
    matchday: &str,
    access: Access,
) -> Option<Response> {
    let matchday = match matchday.parse() {
        Ok(matchday) => matchday,
        Err(_) => return get_season_league_manager(server, season, league, matchday, access),
    };

    let season = season.parse().ok()?;

    if server.requires_authentification(season, &league) && !access.check(season, &league) {
        return redirect_to_login(season, &league);
    }

    server
        .get_matchday(season, league, matchday)
        .map(|response| response.into())
}

#[get("/<season>/<league>/<manager>", rank = 4)]
fn get_season_league_manager(
    server: &State<Server>,
    season: &str,
    league: String,
    manager: &str,
    access: Access,
) -> Option<Response> {
    let season = season.parse().ok()?;
    let manager = manager.replace("_", " ");

    if server.requires_authentification(season, &league) && !access.check(season, &league) {
        return redirect_to_login(season, &league);
    }

    server
        .get_manager(season, league, manager)
        .map(|response| response.into())
}

#[get("/<season>/<league>/<manager>/<matchday>")]
fn get_season_league_manager_matchday(
    server: &State<Server>,
    season: &str,
    league: String,
    manager: &str,
    matchday: &str,
    access: Access,
) -> Option<Response> {
    let season = season.parse().ok()?;
    let manager = manager.replace("_", " ");
    let matchday = matchday.parse().ok()?;

    if server.requires_authentification(season, &league) && !access.check(season, &league) {
        return redirect_to_login(season, &league);
    }

    server
        .get_manager_matchday(season, league, manager, matchday)
        .map(|response| response.into())
}

#[get("/<league_or_season>")]
fn get_league_or_season(server: &State<Server>, league_or_season: &str) -> Option<Response> {
    if let Ok(season) = league_or_season.parse() {
        server.get_season(season).map(|response| response.into())
    } else {
        let season = Season::current().to_string();
        Some(Response::Redirect(Redirect::to(uri!(get_season_league(
            season,
            league_or_season
        )))))
    }
}

#[post("/<season>/<league>/login", data = "<login>")]
fn post_login(
    server: &State<Server>,
    season: &str,
    league: String,
    cookies: &CookieJar,
    login: Form<Login>,
) -> Option<Result<Redirect, Flash<Redirect>>> {
    let season = season.parse().ok()?;

    Some(server.post_login(season, league, cookies, login))
}

mod api {
    use kicker_game::{Matchday, SeasonRound};
    use kicker_server_api::{
        AddAuthentificationRequest, AddClubRequest, AddLeagueRequest, AddManagerRequest,
        AddMatchdayRequest, GetClubResponse, GetIndexResponse, GetManagerResponse,
        GetMatchdayResponse, RemoveClubRequest, RemoveLeagueRequest, RemoveManagerRequest,
        RemoveMatchdayRequest,
    };
    use rocket::Shutdown;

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

    #[get("/api/manager/<season>/<league>/<round>/<manager>")]
    pub fn get_manager(
        server: &State<Server>,
        season: &str,
        league: &str,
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

    #[get("/api/club/<season>/<round>/<club>")]
    pub fn get_club(
        server: &State<Server>,
        season: &str,
        round: &str,
        club: &str,
        _access: AdminAccess,
    ) -> Option<Json<GetClubResponse>> {
        let season: Season = season.parse().ok()?;
        let round: SeasonRound = round.parse().ok()?;
        let club = club.replace("_", " ").replace("-", ".");

        server
            .api_get_club(season, round, club)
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

    #[post("/api/club", data = "<club>")]
    pub fn post_club(
        server: &State<Server>,
        club: Json<AddClubRequest>,
        _access: AdminAccess,
    ) -> Result<(), String> {
        server.api_post_club(&*club).map_err(|err| err.to_string())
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

    #[delete("/api/club", data = "<club>")]
    pub fn delete_club(
        server: &State<Server>,
        club: Json<RemoveClubRequest>,
        _access: AdminAccess,
    ) -> Result<(), String> {
        server
            .api_delete_club(&*club)
            .map_err(|err| err.to_string())
    }

    #[post("/api/shutdown")]
    pub fn shutdown(shutdown: Shutdown, _access: AdminAccess) {
        shutdown.notify()
    }
}
