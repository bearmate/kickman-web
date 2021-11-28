use kicker_game::manager::LeagueAuthentification;
use kicker_game::Season;
use rocket::form::Form;
use rocket::http::{Cookie, CookieJar};
use rocket::outcome::IntoOutcome;
use rocket::request::{FlashMessage, FromRequest};
use rocket::response::{Flash, Redirect};
use rocket_dyn_templates::Template;

use super::Server;

fn default_authentification() -> LeagueAuthentification {
    LeagueAuthentification {
        username: "[REDACTED]".to_string(),
        password: "[REDACTED]".to_string(),
    }
}

pub struct Access(Vec<String>);

impl Access {
    pub fn new(league: &str, season: Season) -> Access {
        let mut access = Access(Vec::new());
        access.push(league, season);
        access
    }

    pub fn push(&mut self, league: &str, season: Season) {
        let access = format!("{}/{}", league, season);
        if !self.0.contains(&access) {
            self.0.push(access);
        }
    }

    pub fn check(&self, league: &str, season: Season) -> bool {
        let access = format!("{}/{}", league, season);
        self.0.contains(&access)
    }
}

#[rocket::async_trait]
impl<'a> FromRequest<'a> for Access {
    type Error = std::convert::Infallible;

    async fn from_request(
        request: &'a rocket::Request<'_>,
    ) -> rocket::request::Outcome<Self, Self::Error> {
        request
            .cookies()
            .get_private("access")
            .and_then(|ref cookie| Some(cookie.into()))
            .or_forward(())
    }
}

impl From<Access> for Cookie<'static> {
    fn from(access: Access) -> Self {
        let value = access.0.join(";");
        Cookie::new("access", value)
    }
}

impl<'a> From<&Cookie<'a>> for Access {
    fn from(cookie: &Cookie<'a>) -> Self {
        Access(cookie.value().split(";").map(|s| s.to_string()).collect())
    }
}

impl std::ops::AddAssign for Access {
    fn add_assign(&mut self, rhs: Self) {
        for entry in rhs.0 {
            self.0.push(entry);
        }
    }
}

pub struct AdminAccess;

#[rocket::async_trait]
impl<'a> FromRequest<'a> for AdminAccess {
    type Error = super::api::ApiError;

    async fn from_request(
        request: &'a rocket::Request<'_>,
    ) -> rocket::request::Outcome<Self, Self::Error> {
        let server = request
            .rocket()
            .state::<Server>()
            .expect("No access to server");

        server
            .admin_access_from_request(request)
            .into_outcome(rocket::http::Status::Unauthorized)
    }
}

#[derive(FromForm)]
pub struct Login<'a> {
    username: &'a str,
    password: &'a str,
}

/// helper functions
impl Server {
    fn admin_authentification(&self) -> String {
        // TODO: get username/password from database
        let username = "[REDACTED]";
        let password = "[REDACTED]";

        let expected = format!("{}:{}", username, password);
        let expected = expected.as_bytes();
        let expected = base64::encode(expected);

        let expected = format!("Basic {}", expected);

        expected
    }

    fn admin_access_from_request<'a>(
        &self,
        request: &'a rocket::Request<'_>,
    ) -> Result<AdminAccess, super::api::ApiError> {
        let auth = request
            .headers()
            .get_one("Authorization")
            .ok_or(super::api::ApiError::MissingAuthentification)?;

        let expected = self.admin_authentification();

        if expected == auth {
            Ok(AdminAccess)
        } else {
            Err(super::api::ApiError::InvalidAuthentification)
        }
    }
}

/// get routes
impl Server {
    pub fn login(
        &self,
        league: String,
        _: Season,
        flash: Option<FlashMessage>,
    ) -> Option<Template> {
        let database = self
            .database
            .lock()
            .expect("Failed to lock database for login check");

        if database.contains_league(&league) {
            Some(Template::render("login", &flash))
        } else {
            None
        }
    }
}

/// post routes
impl Server {
    pub fn do_login(
        &self,
        league: String,
        season: Season,
        cookies: &CookieJar,
        login: Form<Login>,
    ) -> Result<Redirect, Flash<Redirect>> {
        let auth = self
            .database
            .lock()
            .expect("Failed to lock database for username/password check")
            .get_league_authentification(&league, season)
            .cloned()
            .unwrap_or_else(default_authentification);

        if login.username == auth.username && login.password == auth.password {
            update_cookie(cookies, Access::new(&league, season));
            Ok(Redirect::to(format!("/{}/{}/", league, season)))
        } else {
            Err(Flash::error(
                Redirect::to(format!("/{}/{}/login", league, season)),
                "Falscher Nutzername und/oder falsches Passwort.",
            ))
        }
    }
}

fn update_cookie(cookies: &CookieJar, mut access: Access) {
    if let Some(cookie) = cookies.get_private("access") {
        let prev_access: Access = (&cookie).into();
        access += prev_access;
        cookies.remove_private(cookie);
    }

    cookies.add_private(access.into());
}
