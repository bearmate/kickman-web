use kicker_game::assessment::MatchdayAssessment;
use kicker_game::manager::{LeagueAuthentification, ManagerTeam};
use kicker_game::{Season, SeasonMatchday, SeasonRound, Squad};
use serde::{Deserialize, Serialize};

pub type Authentification = LeagueAuthentification;

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct GetIndexResponse {
    pub leagues: Vec<String>,
    pub manager: Vec<IndexManagerIdentifier>,
    pub matchdays: Vec<IndexMatchdayIdentifier>,
    pub clubs: Vec<IndexClubIdentifier>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IndexManagerIdentifier {
    pub league: String,
    pub season: Season,
    pub round: SeasonRound,
    pub manager: String,
    pub hash: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IndexMatchdayIdentifier {
    pub matchday: SeasonMatchday,
    pub hash: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IndexClubIdentifier {
    pub season: Season,
    pub round: SeasonRound,
    pub club: String,
    pub hash: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetManagerResponse {
    pub league: String,
    pub season: Season,
    pub round: SeasonRound,
    pub manager: String,
    pub team: ManagerTeam,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMatchdayResponse {
    pub matchday: SeasonMatchday,
    pub assessment: MatchdayAssessment,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetClubResponse {
    pub club: String,
    pub squad: Squad,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddLeagueRequest {
    pub season: Season,
    pub league: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddAuthentificationRequest {
    pub league: String,
    pub season: Season,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RemoveLeagueRequest {
    pub season: Season,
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

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddClubRequest {
    pub season: Season,
    pub round: SeasonRound,
    pub club: String,
    pub squad: Squad,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RemoveClubRequest {
    pub season: Season,
    pub round: SeasonRound,
    pub club: String,
}
