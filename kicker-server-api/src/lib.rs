use kicker_game::assessment::MatchdayAssessment;
use kicker_game::manager::{LeagueAuthentification, ManagerTeam};
use kicker_game::{Season, SeasonMatchday, SeasonRound};
use serde::{Deserialize, Serialize};

pub type Authentification = LeagueAuthentification;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddLeagueRequest {
    pub league: String,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RemoveLeagueRequest {
    pub league: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddManagerRequest {
    pub league: String,
    pub season: Season,
    pub round: SeasonRound,
    pub manager: String,
    pub team: ManagerTeam,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RemoveManagerRequest {
    pub league: String,
    pub season: Season,
    pub round: SeasonRound,
    pub manager: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddMatchdayRequest {
    pub matchday: SeasonMatchday,
    pub assessment: MatchdayAssessment,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RemoveMatchdayRequest {
    pub matchday: SeasonMatchday,
}
