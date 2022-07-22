use std::collections::BTreeMap;
use std::iter::once;
use std::sync::{Arc, Mutex, MutexGuard};

use kicker_database::{Database, LoadError};
use kicker_game::assessment::{MatchdayAssessment, PlayerAssessment};
use kicker_game::manager::{ManagerTeam, ManagerTeamPosition};
use kicker_game::{Grade, Player, Position, Season, SeasonMatchday, SeasonRound};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Matchday {0} is not available")]
    MatchdayNotFound(SeasonMatchday),
    #[error("Season {0} is not available")]
    SeasonNotFound(Season),
    #[error("Player {0} is not available")]
    PlayerNotFound(Player),
    #[error("League {0} is not available")]
    LeagueNotFound(String),
    #[error("Manager {0}/{1} is not available in season {2} ({3} round)")]
    ManagerNotFound(String, String, Season, SeasonRound),
    #[error("Database error")]
    DatabaseError(#[from] DatabaseError),
}

#[derive(Error, Debug)]
pub enum DatabaseError {
    #[error("Failed to load the database")]
    LoadError(#[from] LoadError),
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub struct StatsProvider {
    database: Arc<Mutex<Database>>,
}

impl StatsProvider {
    pub fn new(database: Arc<Mutex<Database>>) -> StatsProvider {
        StatsProvider { database }
    }

    pub fn matchday_manager_stats(
        &self,
        matchday: &SeasonMatchday,
        league: &str,
        manager: &str,
    ) -> Result<TeamStats> {
        self.lock()
            .matchday_manager_stats(matchday, league, manager)
    }

    pub fn season_manager_stats(
        &self,
        season: Season,
        league: &str,
        manager: &str,
    ) -> Result<ManagerStats> {
        self.lock().season_manager_stats(season, league, manager)
    }

    pub fn matchday_league_stats(
        &self,
        matchday: &SeasonMatchday,
        league: &str,
    ) -> Result<LeagueStats> {
        self.lock().matchday_league_stats(matchday, league)
    }

    pub fn season_league_stats(&self, season: Season, league: &str) -> Result<LeagueStats> {
        self.lock().season_league_stats(season, league)
    }

    fn lock(&self) -> LockedStatsProvider {
        LockedStatsProvider {
            database: self.database.lock().expect("Failed to lock database"),
        }
    }
}

#[derive(Debug, Default)]
pub struct PlayerStats {
    pub grade: Option<Grade>,
    pub games: usize,
    pub goals: usize,
    pub pot_goals: usize,
    pub yr_cards: usize,
    pub pot_yr_cards: usize,
    pub red_cards: usize,
    pub pot_red_cards: usize,
    pub points: isize,
    pub pot_points: isize,
}

impl PlayerStats {
    fn load(position: Position, assessment: Option<&PlayerAssessment>) -> PlayerStats {
        let mut stats = PlayerStats::default();

        if let Some(assessment) = assessment {
            stats.pot_goals = assessment.goals as usize;
            stats.pot_yr_cards = assessment.yr_cards as usize;
            stats.pot_red_cards = assessment.red_cards as usize;

            if let Some(grade) = &assessment.grade {
                stats.games = 1;

                stats.grade = Some(grade.clone());
                stats.goals = stats.pot_goals;
                stats.yr_cards = stats.pot_yr_cards;
                stats.red_cards = stats.pot_red_cards;

                stats.pot_points = grade.as_points() as isize
                    + stats.goals as isize * Self::points_per_goal(position)
                    + stats.yr_cards as isize * -3
                    + stats.red_cards as isize * -6;
            }
        }

        stats
    }

    fn mark_points_as_valid(&mut self) {
        self.points = self.pot_points;
    }

    fn points_per_goal(position: Position) -> isize {
        match position {
            Position::Goalkeeper => 6,
            Position::Defender => 5,
            Position::Midfielder => 4,
            Position::Forward => 3,
        }
    }
}

trait ClubInfoProvider {
    fn get_player_club(
        &self,
        season: Season,
        round: SeasonRound,
        player: &Player,
    ) -> Option<String>;
}

#[derive(Debug)]
pub struct TeamStatsEntry {
    pub player: Player,
    pub club: Option<String>,
    pub stats: PlayerStats,
}

impl TeamStatsEntry {
    fn load(
        season: Season,
        round: SeasonRound,
        player: &Player,
        position: Position,
        club_provider: &impl ClubInfoProvider,
        matchday: Option<&MatchdayAssessment>,
    ) -> TeamStatsEntry {
        let club = club_provider.get_player_club(season, round, player);
        let stats = matchday
            .map(|matchday| PlayerStats::load(position, matchday.get(player)))
            .unwrap_or_default();
        let player = player.clone();
        TeamStatsEntry {
            player,
            club,
            stats,
        }
    }
}

#[derive(Debug)]
pub struct TeamStats {
    pub goalkeeper: [TeamStatsEntry; 1],
    pub sub_goalkeeper: TeamStatsEntry,
    pub defender: [TeamStatsEntry; 3],
    pub sub_defender: TeamStatsEntry,
    pub midfielder: [TeamStatsEntry; 5],
    pub sub_midfielder: TeamStatsEntry,
    pub forward: [TeamStatsEntry; 2],
    pub sub_forward: TeamStatsEntry,
    pub points: isize,
}

impl TeamStats {
    pub fn player(&self) -> impl Iterator<Item = (ManagerTeamPosition, &TeamStatsEntry)> {
        use ManagerTeamPosition::*;
        use Position::*;

        let goalkeeper = self.goalkeeper.iter().map(|x| (Main(Goalkeeper), x));
        let goalkeeper = goalkeeper.chain(once((Substitute(Goalkeeper), &self.sub_goalkeeper)));
        let defender = self.defender.iter().map(|x| (Main(Defender), x));
        let defender = defender.chain(once((Substitute(Defender), &self.sub_defender)));
        let midfielder = self.midfielder.iter().map(|x| (Main(Midfielder), x));
        let midfielder = midfielder.chain(once((Substitute(Midfielder), &self.sub_midfielder)));
        let forward = self.forward.iter().map(|x| (Main(Forward), x));
        let forward = forward.chain(once((Substitute(Forward), &self.sub_forward)));

        goalkeeper.chain(defender).chain(midfielder).chain(forward)
    }

    fn load(
        season: Season,
        round: SeasonRound,
        team: &ManagerTeam,
        club_provider: &impl ClubInfoProvider,
        matchday: Option<&MatchdayAssessment>,
    ) -> TeamStats {
        let goalkeeper = Self::load_goalkeepers(season, round, team, club_provider, matchday);
        let defender = Self::load_defender(season, round, team, club_provider, matchday);
        let midfielder = Self::load_midfielder(season, round, team, club_provider, matchday);
        let forward = Self::load_forward(season, round, team, club_provider, matchday);

        let mut points = 0;
        for player in &goalkeeper.0 {
            points += player.stats.points;
        }
        for player in &defender.0 {
            points += player.stats.points;
        }
        for player in &midfielder.0 {
            points += player.stats.points;
        }
        for player in &forward.0 {
            points += player.stats.points;
        }

        points += goalkeeper.1.stats.points
            + defender.1.stats.points
            + midfielder.1.stats.points
            + forward.1.stats.points;

        TeamStats {
            goalkeeper: goalkeeper.0,
            sub_goalkeeper: goalkeeper.1,
            defender: defender.0,
            sub_defender: defender.1,
            midfielder: midfielder.0,
            sub_midfielder: midfielder.1,
            forward: forward.0,
            sub_forward: forward.1,
            points,
        }
    }

    fn load_goalkeepers(
        season: Season,
        round: SeasonRound,
        team: &ManagerTeam,
        cp: &impl ClubInfoProvider,
        md: Option<&MatchdayAssessment>,
    ) -> ([TeamStatsEntry; 1], TeamStatsEntry) {
        let mut goalkeeper = [TeamStatsEntry::load(
            season,
            round,
            &team.goalkeeper,
            Position::Goalkeeper,
            cp,
            md,
        )];
        let mut sub_goalkeeper = TeamStatsEntry::load(
            season,
            round,
            &team.substitutes.goalkeeper,
            Position::Goalkeeper,
            cp,
            md,
        );

        goalkeeper
            .iter_mut()
            .for_each(|player| player.stats.mark_points_as_valid());
        if goalkeeper.iter().any(|entry| entry.stats.grade.is_none()) {
            sub_goalkeeper.stats.mark_points_as_valid();
        }

        (goalkeeper, sub_goalkeeper)
    }

    fn load_defender(
        season: Season,
        round: SeasonRound,
        team: &ManagerTeam,
        cp: &impl ClubInfoProvider,
        matchday: Option<&MatchdayAssessment>,
    ) -> ([TeamStatsEntry; 3], TeamStatsEntry) {
        let mut defender = [
            TeamStatsEntry::load(
                season,
                round,
                &team.defender[0],
                Position::Defender,
                cp,
                matchday,
            ),
            TeamStatsEntry::load(
                season,
                round,
                &team.defender[1],
                Position::Defender,
                cp,
                matchday,
            ),
            TeamStatsEntry::load(
                season,
                round,
                &team.defender[2],
                Position::Defender,
                cp,
                matchday,
            ),
        ];
        let mut sub_defender = TeamStatsEntry::load(
            season,
            round,
            &team.substitutes.defender,
            Position::Defender,
            cp,
            matchday,
        );

        defender
            .iter_mut()
            .for_each(|player| player.stats.mark_points_as_valid());
        if defender.iter().any(|entry| entry.stats.grade.is_none()) {
            sub_defender.stats.mark_points_as_valid();
        }

        (defender, sub_defender)
    }

    fn load_midfielder(
        season: Season,
        round: SeasonRound,
        team: &ManagerTeam,
        cp: &impl ClubInfoProvider,
        matchday: Option<&MatchdayAssessment>,
    ) -> ([TeamStatsEntry; 5], TeamStatsEntry) {
        let mut midfielder = [
            TeamStatsEntry::load(
                season,
                round,
                &team.midfielder[0],
                Position::Midfielder,
                cp,
                matchday,
            ),
            TeamStatsEntry::load(
                season,
                round,
                &team.midfielder[1],
                Position::Midfielder,
                cp,
                matchday,
            ),
            TeamStatsEntry::load(
                season,
                round,
                &team.midfielder[2],
                Position::Midfielder,
                cp,
                matchday,
            ),
            TeamStatsEntry::load(
                season,
                round,
                &team.midfielder[3],
                Position::Midfielder,
                cp,
                matchday,
            ),
            TeamStatsEntry::load(
                season,
                round,
                &team.midfielder[4],
                Position::Midfielder,
                cp,
                matchday,
            ),
        ];
        let mut sub_midfielder = TeamStatsEntry::load(
            season,
            round,
            &team.substitutes.midfielder,
            Position::Midfielder,
            cp,
            matchday,
        );

        midfielder
            .iter_mut()
            .for_each(|player| player.stats.mark_points_as_valid());
        if midfielder.iter().any(|entry| entry.stats.grade.is_none()) {
            sub_midfielder.stats.mark_points_as_valid();
        }

        (midfielder, sub_midfielder)
    }

    fn load_forward(
        season: Season,
        round: SeasonRound,
        team: &ManagerTeam,
        club_provider: &impl ClubInfoProvider,
        matchday: Option<&MatchdayAssessment>,
    ) -> ([TeamStatsEntry; 2], TeamStatsEntry) {
        let mut forward = [
            TeamStatsEntry::load(
                season,
                round,
                &team.forward[0],
                Position::Forward,
                club_provider,
                matchday,
            ),
            TeamStatsEntry::load(
                season,
                round,
                &team.forward[1],
                Position::Forward,
                club_provider,
                matchday,
            ),
        ];
        let mut sub_forward = TeamStatsEntry::load(
            season,
            round,
            &team.substitutes.forward,
            Position::Forward,
            club_provider,
            matchday,
        );

        forward
            .iter_mut()
            .for_each(|player| player.stats.mark_points_as_valid());
        if forward.iter().any(|entry| entry.stats.grade.is_none()) {
            sub_forward.stats.mark_points_as_valid();
        }

        (forward, sub_forward)
    }

    fn player_stats(&self) -> impl Iterator<Item = &PlayerStats> {
        let goalkeeper = self.goalkeeper.iter().chain(once(&self.sub_goalkeeper));
        let defender = self.defender.iter().chain(once(&self.sub_defender));
        let midfielder = self.midfielder.iter().chain(once(&self.sub_midfielder));
        let forward = self.forward.iter().chain(once(&self.sub_forward));
        let player = goalkeeper.chain(defender).chain(midfielder).chain(forward);
        player.map(|entry| &entry.stats)
    }

    fn player_stats_mut(&mut self) -> impl Iterator<Item = &mut PlayerStats> {
        let goalkeeper = self
            .goalkeeper
            .iter_mut()
            .chain(once(&mut self.sub_goalkeeper));
        let defender = self.defender.iter_mut().chain(once(&mut self.sub_defender));
        let midfielder = self
            .midfielder
            .iter_mut()
            .chain(once(&mut self.sub_midfielder));
        let forward = self.forward.iter_mut().chain(once(&mut self.sub_forward));
        let player = goalkeeper.chain(defender).chain(midfielder).chain(forward);
        player.map(|entry| &mut entry.stats)
    }
}

pub struct ManagerStats {
    pub first_round: TeamStats,
    pub second_round: Option<TeamStats>,
    pub points: isize,
}

impl ManagerStats {
    fn load(
        season: Season,
        first_team: &ManagerTeam,
        second_team: Option<&ManagerTeam>,
        club_provider: &impl ClubInfoProvider,
        first_round: impl Iterator<Item = TeamStats>,
        second_round: Option<impl Iterator<Item = TeamStats>>,
    ) -> ManagerStats {
        let first_round = Self::load_team(
            season,
            SeasonRound::First,
            first_team,
            club_provider,
            first_round,
        );
        let second_round = second_team.map(|second_team| {
            second_round
                .map(|second_round| {
                    Self::load_team(
                        season,
                        SeasonRound::Second,
                        second_team,
                        club_provider,
                        second_round,
                    )
                })
                .unwrap_or_else(|| {
                    TeamStats::load(
                        season,
                        SeasonRound::Second,
                        second_team,
                        club_provider,
                        None,
                    )
                })
        });
        let points =
            first_round.points + second_round.as_ref().map(|stats| stats.points).unwrap_or(0);

        ManagerStats {
            first_round,
            second_round,
            points,
        }
    }

    fn load_team(
        season: Season,
        round: SeasonRound,
        team: &ManagerTeam,
        club_provider: &impl ClubInfoProvider,
        stats: impl Iterator<Item = TeamStats>,
    ) -> TeamStats {
        let mut stats_acc = TeamStats::load(season, round, team, club_provider, None);
        let mut grade_acc = [0; 15];

        let mut points = 0;
        for stats in stats {
            let iter = stats_acc
                .player_stats_mut()
                .zip(stats.player_stats().zip(grade_acc.iter_mut()));

            for (acc, (other, grade_acc)) in iter {
                Self::acc_players(acc, other, grade_acc);
            }

            points += stats.points;
        }

        stats_acc.points = points;

        for (stats, grade_acc) in stats_acc.player_stats_mut().zip(grade_acc.iter()) {
            if stats.games != 0 {
                stats.grade = Grade::from_points((grade_acc / stats.games) as u8);
            }
        }

        stats_acc
    }

    fn acc_players(acc: &mut PlayerStats, other: &PlayerStats, grade_acc: &mut usize) {
        acc.games += other.games;
        acc.goals += other.goals;
        acc.pot_goals += other.pot_goals;
        acc.yr_cards += other.yr_cards;
        acc.pot_yr_cards += other.pot_yr_cards;
        acc.red_cards += other.red_cards;
        acc.pot_red_cards += other.pot_red_cards;
        acc.points += other.points;
        acc.pot_points += other.pot_points;

        *grade_acc += other
            .grade
            .map(|grade| grade.as_points() as usize)
            .unwrap_or(0);
    }
}

#[derive(Debug)]
pub struct LeagueStats {
    pub manager: BTreeMap<String, isize>,
}

struct LockedStatsProvider<'a> {
    database: MutexGuard<'a, Database>,
}

impl<'a> ClubInfoProvider for LockedStatsProvider<'a> {
    fn get_player_club(
        &self,
        season: Season,
        round: SeasonRound,
        player: &Player,
    ) -> Option<String> {
        self.database
            .get_player_club(season, round, player)
            .map(|s| s.to_string())
    }
}

impl<'a> LockedStatsProvider<'a> {
    fn matchday_manager_stats(
        &self,
        matchday: &SeasonMatchday,
        league: &str,
        manager: &str,
    ) -> Result<TeamStats> {
        let season = matchday.season;
        let round = matchday.matchday.season_round();

        if !self.database.contains_league(season, league) {
            return Err(Error::LeagueNotFound(league.to_string()));
        }

        let team = self
            .database
            .get_manager(season, league, round, manager)
            .ok_or_else(|| {
                Error::ManagerNotFound(league.to_string(), manager.to_string(), season, round)
            })?;

        let assessments = self
            .database
            .get_matchday(matchday.season, matchday.matchday)
            .ok_or_else(|| Error::MatchdayNotFound(matchday.clone()))?;

        let season = matchday.season;
        let round = matchday.matchday.season_round();
        let stats = TeamStats::load(season, round, team, self, Some(assessments));
        Ok(stats)
    }

    fn season_manager_stats(
        &self,
        season: Season,
        league: &str,
        manager: &str,
    ) -> Result<ManagerStats> {
        if !self.database.contains_league(season, league) {
            Error::LeagueNotFound(league.to_string());
        }

        let first_team = self
            .database
            .get_manager(season, league, SeasonRound::First, manager)
            .ok_or_else(|| {
                Error::ManagerNotFound(
                    league.to_string(),
                    manager.to_string(),
                    season,
                    SeasonRound::First,
                )
            })?;
        let second_team = self
            .database
            .get_manager(season, league, SeasonRound::Second, manager);

        let first_round = self
            .database
            .matchdays(season)
            .filter_map(|(matchday, assessment)| {
                if matchday.season_round() == SeasonRound::First {
                    Some(TeamStats::load(
                        season,
                        SeasonRound::First,
                        first_team,
                        self,
                        Some(assessment),
                    ))
                } else {
                    None
                }
            });
        let second_round = second_team.map(|second_team| {
            self.database
                .matchdays(season)
                .filter_map(move |(matchday, assessment)| {
                    if matchday.season_round() == SeasonRound::Second {
                        Some(TeamStats::load(
                            season,
                            SeasonRound::Second,
                            second_team,
                            self,
                            Some(assessment),
                        ))
                    } else {
                        None
                    }
                })
        });

        let stats = ManagerStats::load(
            season,
            first_team,
            second_team,
            self,
            first_round,
            second_round,
        );
        Ok(stats)
    }

    fn matchday_league_stats(
        &self,
        matchday: &SeasonMatchday,
        league: &str,
    ) -> Result<LeagueStats> {
        let season = matchday.season;
        let round = matchday.matchday.season_round();

        if !self.database.contains_league(season, league) {
            return Err(Error::LeagueNotFound(league.to_string()));
        }

        let managers: Vec<_> = self.database.manager(season, league, round).collect();
        let assessment = self
            .database
            .get_matchday(matchday.season, matchday.matchday)
            .ok_or_else(|| Error::MatchdayNotFound(matchday.clone()))?;

        let manager: BTreeMap<String, isize> = managers
            .iter()
            .map(|(manager, team)| {
                (
                    manager.to_string(),
                    TeamStats::load(season, round, team, self, Some(assessment)).points,
                )
            })
            .collect();

        Ok(LeagueStats { manager })
    }

    fn season_league_stats(&self, season: Season, league: &str) -> Result<LeagueStats> {
        if !self.database.contains_league(season, league) {
            return Err(Error::LeagueNotFound(league.to_string()));
        }

        let manager: Vec<&str> = self
            .database
            .manager(season, league, SeasonRound::First)
            .map(|(manager, _)| manager.as_str())
            .collect();

        let mut league_stats = BTreeMap::new();

        for manager in manager {
            let stats = self.season_manager_stats(season, league, manager)?;
            league_stats.insert(manager.to_string(), stats.points);
        }

        Ok(LeagueStats {
            manager: league_stats,
        })
    }
}
