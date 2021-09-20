//! Manager and their teams

use std::collections::BTreeMap;

use kicker_core::Position;
#[cfg(feature = "serde1")]
use serde::{Deserialize, Serialize};

use crate::{Player, Season, SeasonRound};

/// A position within a manager team
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy)]
pub enum ManagerTeamPosition {
    Main(Position),
    Substitute(Position),
}

/// A team of players for a manager
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug)]
pub struct ManagerTeam {
    pub goalkeeper: Player,
    pub defender: [Player; 3],
    pub midfielder: [Player; 5],
    pub forward: [Player; 2],
    pub substitutes: ManagerTeamSubstitutes,
}

/// Set of substitutes for a manager team
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug)]
pub struct ManagerTeamSubstitutes {
    pub goalkeeper: Player,
    pub defender: Player,
    pub midfielder: Player,
    pub forward: Player,
}

/// League of managers
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug, Default)]
pub struct ManagerLeague {
    pub managers: BTreeMap<(String, Season, SeasonRound), ManagerTeam>,
}
