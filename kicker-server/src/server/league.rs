use kicker_game::{Matchday, SeasonMatchday};
use kicker_statistics::{Error as StatsError, LeagueStats};
use rocket_dyn_templates::Template;
use serde::{Deserialize, Serialize};

use super::Server;

#[derive(Debug, Deserialize, Serialize)]
struct LeagueTemplateContext {
    matchdays: Vec<MatchdayTemplateContext>,
    manager: Vec<ManagerTemplateContext>,
}

#[derive(Debug, Deserialize, Serialize)]
struct MatchdayTemplateContext {
    text: String,
    link: String,
    selected: bool,
}

#[derive(Debug, Deserialize, Serialize)]
struct ManagerTemplateContext {
    place: usize,
    name: String,
    link: String,
    points: isize,
}

impl Server {
    pub fn index(&self) -> Option<Template> {
        let matchdays = self.matchdays().0;
        let stats = match self.statistics().season_league_stats(self.season(), "buli") {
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

        let manager = manager_template_context(stats, None);
        let matchdays = matchday_template_context(&matchdays, None);
        let context = LeagueTemplateContext { matchdays, manager };

        Some(Template::render("league", &context))
    }

    pub fn matchday(&self, matchday: u8) -> Option<Template> {
        let season = self.season();
        let matchday = Matchday::new(matchday)?;

        let matchdays = self.matchdays().0;
        let stats = match self
            .statistics()
            .matchday_league_stats(&SeasonMatchday { season, matchday }, "buli")
        {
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

        let manager = manager_template_context(stats, Some(matchday));
        let matchdays = matchday_template_context(&matchdays, Some(matchday));
        let context = LeagueTemplateContext { matchdays, manager };

        Some(Template::render("league", &context))
    }
}

fn matchday_template_context(
    matchdays: &[Matchday],
    selected: Option<Matchday>,
) -> Vec<MatchdayTemplateContext> {
    std::iter::once(MatchdayTemplateContext {
        text: format!("Saison ({} Spieltage)", matchdays.len()),
        link: "/".to_string(),
        selected: selected.is_none(),
    })
    .chain(matchdays.iter().map(|matchday| MatchdayTemplateContext {
        text: format!("{}. Spieltag", matchday),
        link: format!("/{}", matchday),
        selected: matches!(selected, Some(md) if md == *matchday),
    }))
    .collect()
}

fn manager_template_context(
    stats: LeagueStats,
    selected: Option<Matchday>,
) -> Vec<ManagerTemplateContext> {
    let mut content: Vec<_> = stats.manager.into_iter().collect();
    content.sort_unstable_by(|lhs, rhs| lhs.1.partial_cmp(&rhs.1).unwrap().reverse());

    content
        .iter()
        .enumerate()
        .map(|(place, (manager, points))| {
            let mut link = manager.replace(" ", "_");
            if let Some(selected) = selected {
                link = format!("{}/{}", link, selected);
            };

            ManagerTemplateContext {
                place: place + 1,
                name: manager.clone(),
                link,
                points: *points,
            }
        })
        .collect()
}
