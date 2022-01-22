use kicker_game::Season;
use rocket_dyn_templates::Template;
use serde::{Deserialize, Serialize};

use super::Server;

#[derive(Debug, Deserialize, Serialize)]
struct SeasonTemplateContext {
    leagues: Vec<SeasonLeagueTemplateContext>,
}

#[derive(Debug, Deserialize, Serialize)]
struct SeasonLeagueTemplateContext {
    league: String,
    link: String,
    authentification: bool,
}

impl Server {
    pub fn season(&self, season: Season) -> Option<Template> {
        let database = self
            .database
            .lock()
            .expect("Failed to lock database for season overview");

        let context = database
            .leagues(season)
            .map(|(name, league)| SeasonLeagueTemplateContext {
                league: name.clone(),
                link: format!("/{}/{}", season, name),
                authentification: league.authentification.is_some(),
            })
            .collect();

        let context = SeasonTemplateContext { leagues: context };

        Some(Template::render("season", context))
    }
}
