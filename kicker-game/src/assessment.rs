//! Matchday and season assessments

use std::collections::BTreeMap;
use std::mem::replace;

#[cfg(feature = "serde1")]
use serde::{Deserialize, Serialize};

use crate::{Grade, Player};

/// Assessment for a single player
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, Default, Hash)]
pub struct PlayerAssessment {
    pub grade: Option<Grade>,
    pub goals: usize,
    pub yr_cards: usize,
    pub red_cards: usize,
}

/// Assessment for a complete matchday
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, Hash)]
pub struct MatchdayAssessment {
    assessments: BTreeMap<Player, PlayerAssessment>,
}

impl MatchdayAssessment {
    /// Creates a new empty matchday assessment
    pub fn new() -> MatchdayAssessment {
        MatchdayAssessment {
            assessments: BTreeMap::new(),
        }
    }

    /// Inserts a complete player assessments
    pub fn insert_assessment(
        &mut self,
        player: Player,
        assessment: PlayerAssessment,
    ) -> Option<PlayerAssessment> {
        self.assessments.insert(player, assessment)
    }

    /// Returns true if an assessment for the players already contained
    pub fn contains(&self, player: &Player) -> bool {
        self.assessments.contains_key(player)
    }

    /// Returns an iterator over all player
    pub fn players(&self) -> impl Iterator<Item = &Player> {
        self.assessments().map(|(player, _)| player)
    }

    /// Returns a specific player assessment
    pub fn get(&self, player: &Player) -> Option<&PlayerAssessment> {
        self.assessments.get(player)
    }

    /// Returns an iterator over all assessments
    pub fn assessments(&self) -> impl Iterator<Item = (&Player, &PlayerAssessment)> {
        self.assessments.iter()
    }

    /// Insert or update a players grade
    pub fn update_grade(&mut self, player: Player, grade: Grade) -> Option<Grade> {
        replace(
            &mut self.assessments.entry(player).or_default().grade,
            Some(grade),
        )
    }

    /// Insert or update a players goals
    pub fn update_goals(&mut self, player: Player, goals: usize) -> usize {
        replace(
            &mut self.assessments.entry(player).or_default().goals,
            goals,
        )
    }

    /// Insert or update a players yellow-red and red cards
    pub fn update_cards(&mut self, player: Player, cards: (usize, usize)) -> (usize, usize) {
        let assessment = self.assessments.entry(player).or_default();
        (
            replace(&mut assessment.yr_cards, cards.0),
            replace(&mut assessment.red_cards, cards.1),
        )
    }

    /// Returns the number of player in the matchday assessment
    pub fn len(&self) -> usize {
        self.assessments.len()
    }
}
