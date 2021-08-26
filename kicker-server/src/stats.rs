use std::collections::BTreeMap;

use kicker::manager::{Season, Team};
use kicker::{Player, PlayerAssessment, PlayerGrade, PlayerPosition};

use crate::storage::*;

pub struct PlayerStatistics {
    pub grade: PlayerGrade,
    pub matches: usize,
    pub potential_goals: usize,
    pub actual_goals: usize,
    pub potential_yr_cards: usize,
    pub actual_yr_cards: usize,
    pub potential_red_cards: usize,
    pub actual_red_cards: usize,
    pub potential_points: isize,
    pub actual_points: isize,
}

impl PlayerStatistics {
    fn new(
        assessment: &PlayerAssessment,
        position: PlayerPosition,
        gets_points: bool,
    ) -> PlayerStatistics {
        let grade = assessment.grade.clone();
        let matches = if grade.is_zero() { 0 } else { 1 };
        let pot_goals = assessment.goals.goals();
        let act_goals = if grade.is_zero() { 0 } else { pot_goals };
        let pot_yr_cards = assessment.yr_cards.cards();
        let act_yr_cards = if grade.is_zero() { 0 } else { pot_yr_cards };
        let pot_red_cards = assessment.red_cards.cards();
        let act_red_cards = if grade.is_zero() { 0 } else { pot_red_cards };

        let pot_points = (grade.points() as isize)
            + (act_yr_cards as isize * -3)
            + (act_red_cards as isize * -6)
            + ((act_goals * Self::goal_points(position)) as isize);

        let act_points = if gets_points { pot_points } else { 0 };

        PlayerStatistics {
            grade,
            matches,
            potential_goals: pot_goals,
            actual_goals: act_goals,
            potential_yr_cards: pot_yr_cards,
            actual_yr_cards: act_yr_cards,
            potential_red_cards: pot_red_cards,
            actual_red_cards: act_red_cards,
            potential_points: pot_points,
            actual_points: act_points,
        }
    }

    fn goal_points(position: PlayerPosition) -> usize {
        match position {
            PlayerPosition::Goalkeeper => 6,
            PlayerPosition::Defender => 5,
            PlayerPosition::Midfielder => 4,
            PlayerPosition::Forward => 3,
        }
    }
}

pub struct ManagerMatchdayStatistics {
    pub player: BTreeMap<(Player, PlayerPosition, bool), PlayerStatistics>,
    pub points: isize,
}

impl ManagerMatchdayStatistics {
    pub fn load(
        manager: &ManagerData,
        match_data: &MatchData,
        matchday: usize,
    ) -> ManagerMatchdayStatistics {
        let mut stats = ManagerMatchdayStatistics {
            player: BTreeMap::new(),
            points: 0,
        };
        let season = matchday_season(matchday);

        let team = match season {
            Season::Winter => &manager.winter_team,
            Season::Summer => manager.summer_team.as_ref().unwrap_or(&manager.winter_team),
        };

        stats.load_team(team, match_data);
        stats
    }

    fn load_team(&mut self, team: &Team, matchday: &MatchData) {
        let count_substitute = self.load_player(
            &team.goalkeeper,
            PlayerPosition::Goalkeeper,
            matchday,
            true,
            false,
        );
        self.load_player(
            &team.substitute_goalkeeper,
            PlayerPosition::Goalkeeper,
            matchday,
            count_substitute,
            true,
        );

        let mut counted_defenders = 0;
        for defender in &team.defender {
            counted_defenders +=
                if self.load_player(defender, PlayerPosition::Defender, matchday, true, false) {
                    1
                } else {
                    0
                };
        }
        self.load_player(
            &team.substitute_defender,
            PlayerPosition::Defender,
            matchday,
            counted_defenders < 3,
            true,
        );

        let mut counted_midfielders = 0;
        for midfielder in &team.midfielder {
            counted_midfielders += if self.load_player(
                midfielder,
                PlayerPosition::Midfielder,
                matchday,
                true,
                false,
            ) {
                1
            } else {
                0
            };
        }
        self.load_player(
            &team.substitute_midfielder,
            PlayerPosition::Midfielder,
            matchday,
            counted_midfielders < 5,
            true,
        );

        let mut counted_forward = 0;
        for forward in &team.forward {
            counted_forward +=
                if self.load_player(forward, PlayerPosition::Forward, matchday, true, false) {
                    1
                } else {
                    0
                };
        }
        self.load_player(
            &team.substitute_forward,
            PlayerPosition::Forward,
            matchday,
            counted_forward < 2,
            true,
        );
    }

    fn load_player(
        &mut self,
        player: &Player,
        position: PlayerPosition,
        matchday: &MatchData,
        gets_points: bool,
        substitute: bool,
    ) -> bool {
        let assessment = matchday
            .assessment
            .get(player)
            .cloned()
            .unwrap_or(PlayerAssessment::empty_with_position(position.clone()));
        let stats = PlayerStatistics::new(&assessment, position.clone(), gets_points);
        let has_played = stats.grade.points() != 0;

        self.points += stats.actual_points;
        assert!(self
            .player
            .insert((player.clone(), position, substitute), stats)
            .is_none());

        has_played
    }
}

pub struct MatchdayStatistics {
    pub managers: BTreeMap<String, isize>,
}

impl MatchdayStatistics {
    pub fn load(
        managers: &BTreeMap<String, ManagerData>,
        match_data: &MatchData,
        matchday: usize,
    ) -> MatchdayStatistics {
        let mut map = BTreeMap::new();

        for (manager, manager_data) in managers {
            let stats = ManagerMatchdayStatistics::load(manager_data, match_data, matchday);
            assert!(map.insert(manager.to_string(), stats.points).is_none());
        }

        MatchdayStatistics { managers: map }
    }
}

pub struct ManagerStatistics {
    pub stats: BTreeMap<(Player, PlayerPosition, bool), PlayerStatistics>,
}

impl ManagerStatistics {
    pub fn load(manager: &ManagerData, matches: &BTreeMap<usize, MatchData>) -> ManagerStatistics {
        let mut stats: BTreeMap<(Player, PlayerPosition, bool), Vec<PlayerStatistics>> =
            BTreeMap::new();

        for (matchday, match_data) in matches {
            let matchday_stat = ManagerMatchdayStatistics::load(manager, match_data, *matchday);
            for (player, player_matchday_stat) in matchday_stat.player {
                let s = stats.entry(player).or_insert(Vec::new());
                s.push(player_matchday_stat);
            }
        }

        let stats = stats
            .into_iter()
            .map(|(player, stats)| {
                let mut grade_points = 0;
                let mut matches = 0;
                let mut potential_goals = 0;
                let mut actual_goals = 0;
                let mut potential_yr_cards = 0;
                let mut actual_yr_cards = 0;
                let mut potential_red_cards = 0;
                let mut actual_red_cards = 0;
                let mut potential_points = 0;
                let mut actual_points = 0;

                for s in stats {
                    grade_points += s.grade.points();
                    matches += s.matches;
                    potential_goals += s.potential_goals;
                    actual_goals += s.actual_goals;
                    potential_yr_cards += s.potential_yr_cards;
                    actual_yr_cards += s.actual_yr_cards;
                    potential_red_cards += s.potential_red_cards;
                    actual_red_cards += s.actual_red_cards;
                    potential_points += s.potential_points;
                    actual_points += s.actual_points;
                }

                grade_points = if matches == 0 {
                    0
                } else {
                    ((grade_points as f32) / (matches as f32)).round() as usize
                };
                let grade = PlayerGrade::from_points(grade_points)
                    .expect("Error while computing mean player grade");

                let stat = PlayerStatistics {
                    grade,
                    matches,
                    potential_goals,
                    actual_goals,
                    potential_yr_cards,
                    actual_yr_cards,
                    potential_red_cards,
                    actual_red_cards,
                    potential_points,
                    actual_points,
                };

                (player, stat)
            })
            .collect();

        ManagerStatistics { stats }
    }
}

fn matchday_season(matchday: usize) -> Season {
    assert!(matchday > 0 && matchday < 35);
    if matchday < 18 {
        Season::Winter
    } else {
        Season::Summer
    }
}

pub struct Statistics {
    pub stats: BTreeMap<String, isize>,
}

impl Statistics {
    pub fn load(data: &YearData) -> Statistics {
        let mut map = BTreeMap::new();

        for (matchday, match_data) in &data.matches {
            let matchday_stats = MatchdayStatistics::load(&data.managers, match_data, *matchday);
            for (manager, points) in matchday_stats.managers {
                let total_points = map.entry(manager).or_insert(0);
                *total_points += points;
            }
        }

        Statistics { stats: map }
    }
}

pub fn get_matchdays(data: &YearData) -> Vec<usize> {
    data.matches.iter().map(|(matchday, _)| *matchday).collect()
}
