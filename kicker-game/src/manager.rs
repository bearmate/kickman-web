//! Manager and their teams

use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

use kicker_core::Position;
#[cfg(feature = "serde1")]
use serde::{Deserialize, Serialize};

use crate::{Player, SeasonRound};

/// Manager league authentification
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug, Clone)]
pub struct LeagueAuthentification {
    pub username: String,
    pub password: String,
}

/// A position within a manager team
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy)]
pub enum ManagerTeamPosition {
    Main(Position),
    Substitute(Position),
}

/// A team of players for a manager
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug, Clone)]
pub struct ManagerTeam {
    pub goalkeeper: Player,
    pub defender: [Player; 3],
    pub midfielder: [Player; 5],
    pub forward: [Player; 2],
    pub substitutes: ManagerTeamSubstitutes,
}

impl Hash for ManagerTeam {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.goalkeeper.hash(state);
        for defender in &self.defender {
            defender.hash(state);
        }
        for midfielder in &self.midfielder {
            midfielder.hash(state);
        }
        for forward in &self.forward {
            forward.hash(state);
        }
        self.substitutes.hash(state);
    }
}

/// Set of substitutes for a manager team
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug, Clone)]
pub struct ManagerTeamSubstitutes {
    pub goalkeeper: Player,
    pub defender: Player,
    pub midfielder: Player,
    pub forward: Player,
}

impl Hash for ManagerTeamSubstitutes {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.goalkeeper.hash(state);
        self.defender.hash(state);
        self.midfielder.hash(state);
        self.forward.hash(state);
    }
}

/// League of managers
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Default)]
pub struct ManagerLeague {
    pub managers: BTreeMap<SeasonRound, BTreeMap<String, ManagerTeam>>,
    pub authentification: Option<LeagueAuthentification>,
}
