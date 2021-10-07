use kicker_game::{Matchday, Season, SeasonMatchday};
use kicker_statistics::{Error as StatsError, LeagueStats};
use rocket_dyn_templates::Template;
use serde::{Deserialize, Serialize};

use super::Server;

#[derive(Debug, Deserialize, Serialize)]
struct LeagueTemplateContext {
    league: String,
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
    pub fn league(&self, league: String, season: Season) -> Option<Template> {
        let matchdays = self.matchdays(season);
        let stats = match self.statistics().season_league_stats(season, &league) {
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

        let link_prefix = format!("/{}/{}", league, season);
        let manager = manager_template_context(&link_prefix, stats, None);
        let matchdays = matchday_template_context(&link_prefix, &matchdays, None);
        let context = LeagueTemplateContext {
            league,
            matchdays,
            manager,
        };

        Some(Template::render("league", &context))
    }

    pub fn matchday(&self, league: String, season: Season, matchday: Matchday) -> Option<Template> {
        let matchdays = self.matchdays(season);
        let stats = match self
            .statistics()
            .matchday_league_stats(&SeasonMatchday { season, matchday }, &league)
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

        let link_prefix = format!("/{}/{}", league, season);
        let manager = manager_template_context(&link_prefix, stats, Some(matchday));
        let matchdays = matchday_template_context(&link_prefix, &matchdays, Some(matchday));
        let context = LeagueTemplateContext {
            league,
            matchdays,
            manager,
        };

        Some(Template::render("league", &context))
    }
}

fn matchday_template_context(
    link_prefix: &str,
    matchdays: &[Matchday],
    selected: Option<Matchday>,
) -> Vec<MatchdayTemplateContext> {
    std::iter::once(MatchdayTemplateContext {
        text: format!("Saison ({} Spieltage)", matchdays.len()),
        link: format!("{}/", link_prefix),
        selected: selected.is_none(),
    })
    .chain(matchdays.iter().map(|matchday| MatchdayTemplateContext {
        text: format!("{}. Spieltag", matchday),
        link: format!("{}/{}", link_prefix, matchday),
        selected: matches!(selected, Some(md) if md == *matchday),
    }))
    .collect()
}

fn manager_template_context(
    link_prefix: &str,
    stats: LeagueStats,
    selected: Option<Matchday>,
) -> Vec<ManagerTemplateContext> {
    let mut content: Vec<_> = stats.manager.into_iter().collect();
    content.sort_unstable_by(|lhs, rhs| lhs.1.partial_cmp(&rhs.1).unwrap().reverse());

    content
        .iter()
        .enumerate()
        .map(|(place, (manager, points))| {
            let link = if let Some(selected) = selected {
                format!("{}/{}/{}", link_prefix, manager.replace(" ", "_"), selected)
            } else {
                format!("{}/{}", link_prefix, manager.replace(" ", "_"))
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
