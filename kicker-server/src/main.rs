use kicker_game::Season;
use rocket::form::Form;
use rocket::http::CookieJar;
use rocket::request::FlashMessage;
use rocket::response::{Flash, Redirect};
use rocket::{uri, State};
use rocket_dyn_templates::Template;
use server::{Access, Login, Server};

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
