use std::collections::BTreeMap;
use std::fmt;
use std::io::{Read, Write};

use serde::{Deserialize, Serialize};

use crate::Player;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Season {
    Winter,
    Summer,
}

impl Season {
    pub fn from_str(s: &str) -> Option<Season> {
        match s.to_lowercase().as_str() {
            "winter" => Some(Season::Winter),
            "summer" => Some(Season::Summer),
            _ => None,
        }
    }
}

impl fmt::Display for Season {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Season::Winter => "winter",
            Season::Summer => "summer",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Year {
    year: usize,
}

impl Year {
    pub fn from_str(s: &str) -> Option<Year> {
        let mut parts = s.split('-');
        let part1 = parts.next()?;
        let part2 = parts.next()?;
        if parts.next().is_some() {
            return None;
        }

        let year: usize = part1.parse().ok()?;
        let next: usize = part2.parse().ok()?;

        if (year % 100) + 1 != next {
            return None;
        }

        Some(Year { year })
    }
}

impl fmt::Display for Year {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.year, (self.year % 100) + 1)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Team {
    pub goalkeeper: Player,
    pub substitute_goalkeeper: Player,
    pub defender: [Player; 3],
    pub substitute_defender: Player,
    pub midfielder: [Player; 5],
    pub substitute_midfielder: Player,
    pub forward: [Player; 2],
    pub substitute_forward: Player,
}

impl Team {
    pub fn serialize<W: Write>(&self, writer: W) -> std::io::Result<()> {
        serde_json::to_writer_pretty(writer, self)?;
        Ok(())
    }

    pub fn deserialize<R: Read>(reader: R) -> std::io::Result<Self> {
        let team = serde_json::from_reader(reader)?;
        Ok(team)
    }
}

#[derive(Debug)]
pub struct Manager {
    pub manager: String,
    pub teams: BTreeMap<Year, BTreeMap<Season, Team>>,
}

impl std::cmp::PartialEq for Manager {
    fn eq(&self, other: &Self) -> bool {
        self.manager == other.manager
    }
}
