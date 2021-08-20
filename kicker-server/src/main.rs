#[macro_use]
extern crate rocket;

use once_cell::sync::OnceCell;
use rocket::response::content::Html;

mod server;
mod stats;
mod storage;

static SERVER: OnceCell<server::Server> = OnceCell::new();

#[get("/")]
fn index() -> Html<String> {
    Html(SERVER.get().expect("Server is not initialized").index())
}

#[get("/<matchday>")]
fn matchday(matchday: usize) -> Option<Html<String>> {
    SERVER
        .get()
        .expect("Server is not initialized")
        .matchday(matchday)
        .map(|s| Html(s))
}

#[get("/<manager>", rank = 2)]
fn manager(manager: &str) -> Option<Html<String>> {
    SERVER
        .get()
        .expect("Server is not initialized")
        .manager(manager)
        .map(|s| Html(s))
}

#[get("/<manager>/<matchday>")]
fn manager_matchday(manager: &str, matchday: usize) -> Option<Html<String>> {
    SERVER
        .get()
        .expect("Server is not initialized")
        .manager_matchday(manager, matchday)
        .map(|s| Html(s))
}

#[launch]
fn rocket() -> _ {
    let server = server::Server::initialize().expect("Failed to initialize server");
    SERVER.set(server).unwrap();

    rocket::build().mount("/", routes![index, matchday, manager, manager_matchday])
}
