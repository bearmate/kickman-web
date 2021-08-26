use build_html::Html as _;
use kicker::manager::Year;
use kicker::PlayerPosition;
use once_cell::sync::OnceCell;
use rocket::response::content::Html;
use rocket::Route;

use crate::auth;
use crate::stats::*;
use crate::storage::{Data, PlayerIndex, YearData};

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
fn get_matchday(matchday: usize, _access: auth::Access) -> Option<Html<String>> {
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
    matchday: usize,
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
    index: PlayerIndex,
    data: Data,
    year: Year,
}

impl Server {
    fn initialize() -> Result<Server, Box<dyn std::error::Error>> {
        let index = PlayerIndex::load()?;
        let data = Data::load()?;
        let year = Year::from_str("2021-22").unwrap();

        Ok(Server { index, data, year })
    }

    fn index(&self) -> String {
        let stats = Statistics::load(self.data());

        let headers = vec!["Platz", "Manager", "Punkte"];
        let mut content: Vec<_> = stats.stats.into_iter().collect();
        content.sort_unstable_by(|lhs, rhs| lhs.1.partial_cmp(&rhs.1).unwrap().reverse());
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

    fn matchday(&self, matchday: usize) -> Option<String> {
        let data = self.data();
        let match_data = data.matches.get(&matchday)?;
        let stats = MatchdayStatistics::load(&data.managers, match_data, matchday);

        let headers = vec!["Platz", "Manager", "Punkte"];
        let mut content: Vec<_> = stats.managers.into_iter().collect();
        content.sort_unstable_by(|lhs, rhs| lhs.1.partial_cmp(&rhs.1).unwrap().reverse());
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
        let data = self.data();
        let manager_data = data.managers.get(&manager.replace("_", " "))?;
        let stats = ManagerStatistics::load(manager_data, &data.matches);

        let headers = vec![
            "Spieler", "Position", "Verein", "Note", "Spiele", "Tore", "Gelb-Rot", "Rot", "Punkte",
        ];

        let mut content: Vec<_> = stats.stats.into_iter().collect();
        content.sort_unstable_by(|lhs, rhs| {
            (&lhs.0 .1, &lhs.0 .2)
                .partial_cmp(&(&rhs.0 .1, &rhs.0 .2))
                .unwrap()
        });
        let content = content
            .iter()
            .map(|((player, position, substitute), stat)| {
                let club = self
                    .index
                    .get(player)
                    .map(|club| club.to_string())
                    .unwrap_or_default();
                let player = player.name();
                let mut position = match *position {
                    PlayerPosition::Goalkeeper => "Tor".to_string(),
                    PlayerPosition::Defender => "Abwehr".to_string(),
                    PlayerPosition::Midfielder => "Mittelfeld".to_string(),
                    PlayerPosition::Forward => "Sturm".to_string(),
                };
                if *substitute {
                    position = format!("[{}]", position);
                }
                let grade = stat.grade.to_string();
                let matches = stat.matches.to_string();
                let mut goals = stat.actual_goals.to_string();
                if stat.actual_goals != stat.potential_goals {
                    goals += &format!(" ({})", stat.potential_goals);
                }
                let mut yr_cards = stat.actual_yr_cards.to_string();
                if stat.actual_yr_cards != stat.potential_yr_cards {
                    yr_cards += &format!(" ({})", stat.potential_yr_cards);
                }
                let mut red_cards = stat.actual_red_cards.to_string();
                if stat.actual_red_cards != stat.potential_red_cards {
                    red_cards += &format!(" ({})", stat.potential_red_cards);
                }
                let mut points = stat.actual_points.to_string();
                if stat.actual_points != stat.potential_points {
                    points += &format!(" ({})", stat.potential_points);
                }

                vec![
                    player, position, club, grade, matches, goals, yr_cards, red_cards, points,
                ]
            });

        let caption = format!("<h1>{}</h1>", &manager.replace("_", " "));
        let table = Self::table(&headers, content);
        let matchday_selection = self.matchday_selection(manager, None);
        let back_link = "<a href=\"..\">Zurück</a>";

        Some(caption + &matchday_selection + &table + back_link)
    }

    fn manager_matchday(&self, manager: &str, matchday: usize) -> Option<String> {
        let data = self.data();
        let manager_data = data.managers.get(&manager.replace("_", " "))?;
        let match_data = data.matches.get(&matchday)?;
        let stats = ManagerMatchdayStatistics::load(manager_data, match_data, matchday);

        let headers = vec![
            "Spieler", "Position", "Verein", "Note", "Tore", "Gelb-Rot", "Rot", "Punkte",
        ];

        let mut content: Vec<_> = stats.player.into_iter().collect();
        content.sort_unstable_by(|lhs, rhs| {
            (&lhs.0 .1, &lhs.0 .2)
                .partial_cmp(&(&rhs.0 .1, &rhs.0 .2))
                .unwrap()
        });
        let content = content
            .iter()
            .map(|((player, position, substitute), stat)| {
                let club = self
                    .index
                    .get(player)
                    .map(|club| club.to_string())
                    .unwrap_or_default();
                let player = player.name();
                let mut position = match *position {
                    PlayerPosition::Goalkeeper => "Tor".to_string(),
                    PlayerPosition::Defender => "Abwehr".to_string(),
                    PlayerPosition::Midfielder => "Mittelfeld".to_string(),
                    PlayerPosition::Forward => "Sturm".to_string(),
                };
                if *substitute {
                    position = format!("[{}]", position);
                }
                let mut points = stat.actual_points.to_string();
                if stat.actual_points != stat.potential_points {
                    points += &format!(" ({})", stat.potential_points);
                }

                vec![
                    player,
                    position,
                    club,
                    stat.grade.to_string(),
                    stat.potential_goals.to_string(),
                    stat.potential_yr_cards.to_string(),
                    stat.potential_red_cards.to_string(),
                    points,
                ]
            });

        let caption = format!("<h1>{}</h1>", &manager.replace("_", " "));
        let table = Self::table(&headers, content);
        let matchday_selection = self.matchday_selection(manager, Some(matchday));
        let back_link = format!("<a href=\"../{}\">Zurück</a>", matchday);

        Some(caption + &matchday_selection + &table + &back_link)
    }

    fn data(&self) -> &YearData {
        self.data
            .data
            .get(&self.year)
            .expect("Could not find data for current year")
    }

    fn matchday_selection(&self, path: &str, selected: Option<usize>) -> String {
        let matchdays = get_matchdays(self.data());
        let current_matchday = matchdays.len();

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

        for matchday in get_matchdays(self.data()) {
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
