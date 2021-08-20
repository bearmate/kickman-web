use build_html::Html;
use kicker::manager::Year;
use kicker::PlayerPosition;

use crate::stats::*;
use crate::storage::{Data, YearData};

#[derive(Debug)]
pub struct Server {
    data: Data,
    year: Year,
}

impl Server {
    pub fn initialize() -> Result<Server, Box<dyn std::error::Error>> {
        let data = Data::load()?;
        let year = Year::from_str("2021-22").unwrap();

        Ok(Server { data, year })
    }

    pub fn index(&self) -> String {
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

        Self::table(&headers, content)
    }

    pub fn matchday(&self, matchday: usize) -> Option<String> {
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
                    format!("<a href=\"/{}\">{}</a>", manager.replace(" ", "_"), manager),
                    points.to_string(),
                ]
            });

        Some(Self::table(&headers, content))
    }

    pub fn manager(&self, manager: &str) -> Option<String> {
        let data = self.data();
        let manager = data.managers.get(&manager.replace("_", " "))?;
        let stats = ManagerStatistics::load(manager, &data.matches);

        let headers = vec![
            "Spieler", "Position", "Note", "Tore", "Gelb-Rot", "Rot", "Punkte",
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
                    stat.grade.to_string(),
                    stat.goals.to_string(),
                    stat.yr_cards.to_string(),
                    stat.red_cards.to_string(),
                    points,
                ]
            });

        Some(Self::table(&headers, content))
    }

    pub fn manager_matchday(&self, manager: &str, matchday: usize) -> Option<String> {
        let data = self.data();
        let manager = data.managers.get(&manager.replace("_", " "))?;
        let match_data = data.matches.get(&matchday)?;
        let stats = ManagerMatchdayStatistics::load(manager, match_data, matchday);

        let headers = vec![
            "Spieler", "Position", "Note", "Tore", "Gelb-Rot", "Rot", "Punkte",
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
                    stat.grade.to_string(),
                    stat.goals.to_string(),
                    stat.yr_cards.to_string(),
                    stat.red_cards.to_string(),
                    points,
                ]
            });

        Some(Self::table(&headers, content))
    }

    fn data(&self) -> &YearData {
        self.data
            .data
            .get(&self.year)
            .expect("Could not find data for current year")
    }

    fn table<I: Iterator<Item = Vec<String>>>(header: &[&str], iter: I) -> String {
        let mut table = Some(build_html::Table::new());
        table = Some(table.take().unwrap().add_header_row(header));
        table = Some(
            table
                .take()
                .unwrap()
                .with_attributes([("cellspacing", "10")]),
        );

        for s in iter {
            table = Some(table.take().unwrap().add_body_row(s));
        }

        table.take().unwrap().to_html_string()
    }
}
