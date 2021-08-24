use rocket_dyn_templates::Template;

#[macro_use]
extern crate rocket;

mod auth;
mod server;
mod stats;
mod storage;

#[launch]
fn rocket() -> _ {
    server::initialize();

    let mut routes = server::routes();
    routes.append(&mut auth::routes());
    rocket::build()
        .attach(Template::fairing())
        .mount("/", routes)
}
