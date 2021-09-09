//! Kicker manager game
//!
//! This crate provides the types and basic building blocks for the kicker
//! manager game.

pub use kicker_core::*;

/// A team of players for a manager
pub struct ManagerTeam {
    pub goalkeeper: Player,
    pub defender: [Player; 3],
    pub midfielder: [Player; 5],
    pub forward: [Player; 2],
    pub substitutes: ManagerTeamSubstitutes,
}

/// Set of substitutes for a manager team
pub struct ManagerTeamSubstitutes {
    pub goalkeeper: Player,
    pub defender: Player,
    pub midfielder: Player,
    pub forward: Player,
}
