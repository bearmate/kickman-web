use rocket::form::Form;
use rocket::http::{Cookie, CookieJar};
use rocket::outcome::IntoOutcome;
use rocket::request::{FlashMessage, FromRequest};
use rocket::response::{Flash, Redirect};
use rocket::Route;
use rocket_dyn_templates::Template;

const USERNAME: &'static str = "[REDACTED]";
const PASSWORD: &'static str = "[REDACTED]";

pub struct Access;

#[rocket::async_trait]
impl<'a> FromRequest<'a> for Access {
    type Error = std::convert::Infallible;

    async fn from_request(
        request: &'a rocket::Request<'_>,
    ) -> rocket::request::Outcome<Self, Self::Error> {
        request
            .cookies()
            .get_private("access")
            .and_then(|_| Some(Access))
            .or_forward(())
    }
}

#[derive(FromForm)]
struct Login<'a> {
    username: &'a str,
    password: &'a str,
}

#[get("/<_..>", rank = 5)]
fn get_no_auth() -> Redirect {
    Redirect::to(rocket::uri!("/login"))
}

#[get("/login", rank = 1)]
fn get_logged_in(_access: Access) -> Redirect {
    Redirect::to(rocket::uri!("/"))
}

#[get("/login", rank = 2)]
fn get_login(flash: Option<FlashMessage>) -> Template {
    Template::render("login", &flash)
}

#[post("/login", data = "<login>")]
fn post_login(jar: &CookieJar, login: Form<Login>) -> Result<Redirect, Flash<Redirect>> {
    if login.username == USERNAME && login.password == PASSWORD {
        jar.add_private(Cookie::named("access"));
        Ok(Redirect::to(rocket::uri!("/")))
    } else {
        Err(Flash::error(
            Redirect::to(rocket::uri!("/login")),
            "Falscher Nutzername und/oder falsches Passwort.",
        ))
    }
}

pub fn routes() -> Vec<Route> {
    routes![get_no_auth, get_logged_in, get_login, post_login]
}
