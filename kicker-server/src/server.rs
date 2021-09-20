use std::path::Path;
use std::str::FromStr;
use std::sync::{Arc, Mutex};

use build_html::Html as _;
use kicker_database::Database;
use kicker_game::manager::ManagerTeamPosition;
use kicker_game::{Matchday, Position, Season, SeasonMatchday};
use kicker_statistics::StatsProvider;
use once_cell::sync::OnceCell;
use rocket::response::content::Html;
use rocket::Route;

use crate::auth;

static SERVER: OnceCell<Server> = OnceCell::new();

pub fn initialize() {
    let server = Server::initialize().expect("Failed to initialize server");
    SERVER.set(server).unwrap();
}

#[get("/", rank = 1)]
fn get_index(_access: auth::Access) -> Html<String> {
    Html(SERVER.get().expect("Server is not initialized").index())
}

#[get("/<matchday>", rank = 3)]
fn get_matchday(matchday: u8, _access: auth::Access) -> Option<Html<String>> {
    SERVER
        .get()
        .expect("Server is not initialized")
        .matchday(matchday)
        .map(|s| Html(s))
}

#[get("/<manager>", rank = 4)]
fn get_manager(manager: &str, _access: auth::Access) -> Option<Html<String>> {
    SERVER
        .get()
        .expect("Server is not initialized")
        .manager(manager)
        .map(|s| Html(s))
}

#[get("/<manager>/<matchday>", rank = 3)]
fn get_manager_matchday(
    manager: &str,
    matchday: u8,
    _access: auth::Access,
) -> Option<Html<String>> {
    SERVER
        .get()
        .expect("Server is not initialized")
        .manager_matchday(manager, matchday)
        .map(|s| Html(s))
}

pub fn routes() -> Vec<Route> {
    routes![get_index, get_matchday, get_manager, get_manager_matchday]
}

#[derive(Debug)]
struct Server {
    database: Arc<Mutex<Database>>,
    season: Season,
}

impl Server {
    fn initialize() -> Result<Server, Box<dyn std::error::Error>> {
        let database = Arc::new(Mutex::new(Database::init(&Path::new("./data"))?));
        let season = Season::from_str("2021-22").unwrap();

        Ok(Server { database, season })
    }

    fn statistics(&self) -> StatsProvider {
        StatsProvider::new(self.database.clone())
    }

    fn index(&self) -> String {
        let stats = self
            .statistics()
            .season_league_stats(self.season, "buli")
            .expect("Failed to find season league stats");

        let mut content: Vec<_> = stats.manager.into_iter().collect();
        content.sort_unstable_by(|lhs, rhs| lhs.1.partial_cmp(&rhs.1).unwrap().reverse());

        let headers = vec!["Platz", "Manager", "Punkte"];
        let content = content
            .iter()
            .enumerate()
            .map(|(place, (manager, points))| {
                vec![
                    (place + 1).to_string(),
                    format!("<a href=\"/{}\">{}</a>", manager.replace(" ", "_"), manager),
                    points.to_string(),
                ]
            });

        let table = Self::table(&headers, content);
        let matchday_selection = self.matchday_selection("", None);
        matchday_selection + &table
    }

    fn matchday(&self, matchday: u8) -> Option<String> {
        let season_matchday = SeasonMatchday {
            season: self.season,
            matchday: Matchday::new(matchday)?,
        };
        let stats = self
            .statistics()
            .matchday_league_stats(&season_matchday, "buli")
            .expect("Failed to find matchday league stats");

        let mut content: Vec<_> = stats.manager.into_iter().collect();
        content.sort_unstable_by(|lhs, rhs| lhs.1.partial_cmp(&rhs.1).unwrap().reverse());

        let headers = vec!["Platz", "Manager", "Punkte"];
        let content = content
            .iter()
            .enumerate()
            .map(|(place, (manager, points))| {
                vec![
                    (place + 1).to_string(),
                    format!(
                        "<a href=\"/{}/{}\">{}</a>",
                        manager.replace(" ", "_"),
                        matchday,
                        manager
                    ),
                    points.to_string(),
                ]
            });

        let table = Self::table(&headers, content);
        let matchday_selection = self.matchday_selection("", Some(matchday));
        Some(matchday_selection + &table)
    }

    fn manager(&self, manager: &str) -> Option<String> {
        let stats = self
            .statistics()
            .season_manager_stats(self.season, "buli", &manager.replace("_", " "))
            .expect("Failed to find season manager stats");

        // TODO: stats for the second round
        let stats = stats.first_round;
        let points = stats.points;

        let headers = vec![
            "Spieler", "Position", "Verein", "Note", "Spiele", "Tore", "Gelb-Rot", "Rot", "Punkte",
        ];

        let content = stats
            .player()
            .map(|(pos, entry)| {
                let pos_to_str = |pos| match pos {
                    Position::Goalkeeper => "Tor",
                    Position::Defender => "Abwehr",
                    Position::Midfielder => "Mittelfeld",
                    Position::Forward => "Sturm",
                };
                let pos_to_str = |pos| match pos {
                    ManagerTeamPosition::Main(pos) => pos_to_str(pos).to_string(),
                    ManagerTeamPosition::Substitute(pos) => format!("[{}]", pos_to_str(pos)),
                };

                let club = entry.club.as_deref().unwrap_or("-").to_string();
                let player = entry.player.to_string();
                let position = pos_to_str(pos);
                let grade = entry
                    .stats
                    .grade
                    .as_ref()
                    .map(|grade| grade.to_string())
                    .unwrap_or_else(|| "_".to_string());
                let games = entry.stats.games.to_string();
                let mut goals = entry.stats.goals.to_string();
                if entry.stats.goals != entry.stats.pot_goals {
                    goals += &format!(" ({})", entry.stats.pot_goals);
                }
                let mut yr_cards = entry.stats.yr_cards.to_string();
                if entry.stats.yr_cards != entry.stats.pot_yr_cards {
                    yr_cards += &format!(" ({})", entry.stats.pot_yr_cards);
                }
                let mut red_cards = entry.stats.red_cards.to_string();
                if entry.stats.red_cards != entry.stats.pot_red_cards {
                    red_cards += &format!(" ({})", entry.stats.pot_red_cards);
                }
                let mut points = entry.stats.points.to_string();
                if entry.stats.points != entry.stats.pot_points {
                    points += &format!(" ({})", entry.stats.pot_points);
                }

                vec![
                    player, position, club, grade, games, goals, yr_cards, red_cards, points,
                ]
            })
            .chain(std::iter::once(vec![
                String::new(), // player
                String::new(), // position
                String::new(), // club
                String::new(), // grade
                String::new(), // games
                String::new(), // goals
                String::new(), // yr_cards
                String::new(), // red_cards
                points.to_string(),
            ]));

        let caption = format!("<h1>{}</h1>", &manager.replace("_", " "));
        let table = Self::table(&headers, content);
        let matchday_selection = self.matchday_selection(manager, None);
        let back_link = "<a href=\"..\">Zurück</a>";

        Some(caption + &matchday_selection + &table + back_link)
    }

    fn manager_matchday(&self, manager: &str, matchday: u8) -> Option<String> {
        let season_matchday = SeasonMatchday {
            season: self.season,
            matchday: Matchday::new(matchday)?,
        };
        let stats = self
            .statistics()
            .matchday_manager_stats(&season_matchday, "buli", &manager.replace("_", " "))
            .expect("Failed to find matchday manager stats");
        let points = stats.points;

        let content = stats
            .player()
            .map(|(pos, entry)| {
                let pos_to_str = |pos| match pos {
                    Position::Goalkeeper => "Tor",
                    Position::Defender => "Abwehr",
                    Position::Midfielder => "Mittelfeld",
                    Position::Forward => "Sturm",
                };
                let pos_to_str = |pos| match pos {
                    ManagerTeamPosition::Main(pos) => pos_to_str(pos).to_string(),
                    ManagerTeamPosition::Substitute(pos) => format!("[{}]", pos_to_str(pos)),
                };

                let club = entry.club.as_deref().unwrap_or("-").to_string();
                let player = entry.player.to_string();
                let position = pos_to_str(pos);
                let grade = entry
                    .stats
                    .grade
                    .as_ref()
                    .map(|grade| grade.to_string())
                    .unwrap_or_else(|| "-".to_string());
                let goals = entry.stats.pot_goals.to_string();
                let yr_cards = entry.stats.pot_yr_cards.to_string();
                let red_cards = entry.stats.pot_red_cards.to_string();
                let mut points = entry.stats.points.to_string();
                if entry.stats.points != entry.stats.pot_points {
                    points += &format!(" ({})", entry.stats.pot_points);
                }

                vec![
                    player, position, club, grade, goals, yr_cards, red_cards, points,
                ]
            })
            .chain(std::iter::once(vec![
                String::new(), // player
                String::new(), // position
                String::new(), // club
                String::new(), // grade
                String::new(), // goals
                String::new(), // yr_cards
                String::new(), // red_cards
                points.to_string(),
            ]));

        let headers = vec![
            "Spieler", "Position", "Verein", "Note", "Tore", "Gelb-Rot", "Rot", "Punkte",
        ];

        let caption = format!("<h1>{}</h1>", &manager.replace("_", " "));
        let table = Self::table(&headers, content);
        let matchday_selection = self.matchday_selection(manager, Some(matchday));
        let back_link = format!("<a href=\"../{}\">Zurück</a>", matchday);

        Some(caption + &matchday_selection + &table + &back_link)
    }

    fn matchday_selection(&self, path: &str, selected: Option<u8>) -> String {
        let mut matchdays: Vec<_> = self
            .database
            .lock()
            .expect("Failed to lock database (matchday selection)")
            .matchdays()
            .map(|md| md.0.matchday)
            .collect();
        matchdays.sort();

        let current_matchday = matchdays.last().expect("No matchdays available");

        let mut s = "<select onchange=\"location.pathname = this.value;\">".to_string();

        s += &format!(
            "<option value=\"{}\" {}>Saison ({}. Spieltag)</option>",
            selected
                .as_ref()
                .map(|_| path)
                .unwrap_or("location.pathname"),
            selected.as_ref().map_or("selected", |_| ""),
            current_matchday
        );

        for matchday in matchdays {
            let matchday: u8 = matchday.into();
            s += &format!(
                "<option value=\"{0}/{1}\" {2}>Spieltag {1}</option>",
                path,
                matchday,
                if matches!(selected.as_ref(), Some(day) if matchday == *day) {
                    "selected"
                } else {
                    ""
                }
            );
        }

        s += "</select>";
        s
    }

    fn table<I: Iterator<Item = Vec<String>>>(header: &[&str], iter: I) -> String {
        let mut table = build_html::Table::new();
        table = table.add_header_row(header);
        table = table.with_attributes([("cellspacing", "10")]);

        for s in iter {
            table = table.add_body_row(s);
        }

        table.to_html_string()
    }
}
