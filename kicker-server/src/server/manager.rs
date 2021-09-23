use kicker_game::manager::ManagerTeamPosition;
use kicker_game::{Matchday, Position, SeasonMatchday};
use kicker_statistics::{Error as StatsError, TeamStats};
use rocket_dyn_templates::Template;
use serde::{Deserialize, Serialize};

use super::Server;

#[derive(Debug, Deserialize, Serialize)]
struct ManagerTemplateContext {
    manager: String,
    matchdays: Vec<MatchdayTemplateContext>,
    player: Vec<PlayerTemplateContext>,
    points: isize,
    back: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct MatchdayTemplateContext {
    text: String,
    link: String,
    selected: bool,
}

#[derive(Debug, Deserialize, Serialize)]
struct PlayerTemplateContext {
    full_name: String,
    last_name: String,
    position_long: String,
    position_short: String,
    club: String,
    grade: String,
    games: usize,
    goals_long: String,
    goals_short: String,
    yr_cards_long: String,
    yr_cards_short: String,
    red_cards_long: String,
    red_cards_short: String,
    points: isize,
}

enum Mode {
    Long,
    Short,
}

impl Server {
    pub fn manager(&self, manager: &str) -> Option<Template> {
        let matchdays = self.matchdays().0;
        let matchdays = matchday_template_context(&matchdays, manager, None);

        let stats = match self.statistics().season_manager_stats(
            self.season(),
            "buli",
            &manager.replace("_", " "),
        ) {
            Err(StatsError::DatabaseError(err)) => panic!("Database error: {}", err),
            Err(
                StatsError::LeagueNotFound(_)
                | StatsError::ManagerNotFound(_, _, _, _)
                | StatsError::MatchdayNotFound(_)
                | StatsError::PlayerNotFound(_)
                | StatsError::SeasonNotFound(_),
            ) => return None,
            Ok(stats) => stats,
        };

        // TODO: evaluate team in second round
        let stats = stats.first_round;

        let points = stats.points;
        let player = player_template_context(stats);

        let manager = manager.to_string();
        let back = "/".to_string();

        let context = ManagerTemplateContext {
            manager,
            matchdays,
            player,
            points,
            back,
        };

        Some(Template::render("manager", &context))
    }

    pub fn manager_matchday(&self, manager: &str, matchday: u8) -> Option<Template> {
        let matchday = Matchday::new(matchday)?;
        let matchdays = self.matchdays().0;
        let matchdays = matchday_template_context(&matchdays, manager, Some(matchday));

        let season_matchday = SeasonMatchday {
            season: self.season(),
            matchday,
        };
        let stats = match self.statistics().matchday_manager_stats(
            &season_matchday,
            "buli",
            &manager.replace("_", " "),
        ) {
            Err(StatsError::DatabaseError(err)) => panic!("Database error: {}", err),
            Err(
                StatsError::LeagueNotFound(_)
                | StatsError::ManagerNotFound(_, _, _, _)
                | StatsError::MatchdayNotFound(_)
                | StatsError::PlayerNotFound(_)
                | StatsError::SeasonNotFound(_),
            ) => return None,
            Ok(stats) => stats,
        };

        let points = stats.points;
        let player = player_template_context(stats);

        let manager = manager.to_string();
        let back = format!("/{}", matchday);

        let context = ManagerTemplateContext {
            manager,
            matchdays,
            player,
            points,
            back,
        };

        Some(Template::render("manager", &context))
    }
}

fn matchday_template_context(
    matchdays: &[Matchday],
    manager: &str,
    selected: Option<Matchday>,
) -> Vec<MatchdayTemplateContext> {
    std::iter::once(MatchdayTemplateContext {
        text: format!("Saison ({} Spieltage)", matchdays.len()),
        link: format!("/{}", manager.replace(" ", "_")),
        selected: selected.is_none(),
    })
    .chain(matchdays.iter().map(|matchday| MatchdayTemplateContext {
        text: format!("{}. Spieltag", matchday),
        link: format!("/{}/{}", manager.replace(" ", "_"), matchday),
        selected: matches!(selected, Some(md) if md == *matchday),
    }))
    .collect()
}

fn player_template_context(stats: TeamStats) -> Vec<PlayerTemplateContext> {
    stats
        .player()
        .map(|(pos, entry)| {
            let placeholder = || "-".to_string();

            PlayerTemplateContext {
                full_name: entry.player.name(),
                last_name: entry.player.last_name().to_string(),
                position_long: pos_to_str(pos, Mode::Long),
                position_short: pos_to_str(pos, Mode::Short),
                club: entry.club.clone().unwrap_or_else(placeholder),
                grade: entry
                    .stats
                    .grade
                    .map(|grade| grade.to_string())
                    .unwrap_or_else(placeholder),
                games: entry.stats.games,
                goals_long: x_to_str(entry.stats.goals, entry.stats.pot_goals, Mode::Long),
                goals_short: x_to_str(entry.stats.goals, entry.stats.pot_goals, Mode::Short),
                yr_cards_long: x_to_str(entry.stats.yr_cards, entry.stats.pot_yr_cards, Mode::Long),
                yr_cards_short: x_to_str(
                    entry.stats.yr_cards,
                    entry.stats.pot_yr_cards,
                    Mode::Short,
                ),
                red_cards_long: x_to_str(
                    entry.stats.red_cards,
                    entry.stats.pot_red_cards,
                    Mode::Long,
                ),
                red_cards_short: x_to_str(
                    entry.stats.red_cards,
                    entry.stats.pot_red_cards,
                    Mode::Short,
                ),
                points: entry.stats.points,
            }
        })
        .collect()
}

fn x_to_str<T: std::fmt::Display + std::cmp::PartialEq>(x: T, pot: T, mode: Mode) -> String {
    match mode {
        Mode::Long if x != pot => format!("{} [{}]", x, pot),
        _ => x.to_string(),
    }
}

fn pos_to_str(pos: ManagerTeamPosition, mode: Mode) -> String {
    match pos {
        ManagerTeamPosition::Main(pos) => format!("{}", _pos_to_str(pos, mode)),
        ManagerTeamPosition::Substitute(pos) => format!("[{}]", _pos_to_str(pos, mode)),
    }
}

fn _pos_to_str(pos: Position, mode: Mode) -> &'static str {
    match mode {
        Mode::Long => match pos {
            Position::Goalkeeper => "Torwart",
            Position::Defender => "Abwehr",
            Position::Midfielder => "Mittelfeld",
            Position::Forward => "Sturm",
        },
        Mode::Short => match pos {
            Position::Goalkeeper => "Tor",
            Position::Defender => "Abw",
            Position::Midfielder => "Mit",
            Position::Forward => "Stu",
        },
    }
}
