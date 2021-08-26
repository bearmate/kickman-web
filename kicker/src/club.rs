use std::collections::BTreeMap;
use std::fmt;
use std::io::{Read, Write};

use serde::{Deserialize, Serialize};

use crate::{Player, PlayerPosition};

#[derive(Debug)]
pub struct Bundesliga {
    pub clubs: BTreeMap<ClubName, Club>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ClubName(String);

impl ClubName {
    pub fn new(s: String) -> ClubName {
        ClubName(s)
    }
}

impl fmt::Display for ClubName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

#[derive(Debug)]
pub struct Club {
    pub goalkeeper: Vec<Player>,
    pub defender: Vec<Player>,
    pub midfielder: Vec<Player>,
    pub forward: Vec<Player>,
}

impl Club {
    pub fn player(&self) -> Vec<&Player> {
        let mut player = Vec::new();
        for p in &self.goalkeeper {
            player.push(p);
        }
        for p in &self.defender {
            player.push(p);
        }
        for p in &self.midfielder {
            player.push(p);
        }
        for p in &self.forward {
            player.push(p);
        }
        player
    }

    pub fn len(&self) -> usize {
        self.goalkeeper.len() + self.defender.len() + self.midfielder.len() + self.forward.len()
    }

    pub fn serialize<W: Write>(&self, writer: W) -> std::io::Result<()> {
        let mut writer = csv::Writer::from_writer(writer);
        let mut serialize_player = |player: &Player, position: PlayerPosition| {
            let entry = CsvEntry {
                last_name: player.last_name.clone(),
                first_name: player.first_name.clone(),
                position: position.to_string(),
            };
            writer.serialize(entry)
        };

        for player in &self.goalkeeper {
            serialize_player(player, PlayerPosition::Goalkeeper)?;
        }
        for player in &self.defender {
            serialize_player(player, PlayerPosition::Defender)?;
        }
        for player in &self.midfielder {
            serialize_player(player, PlayerPosition::Midfielder)?;
        }
        for player in &self.forward {
            serialize_player(player, PlayerPosition::Forward)?;
        }

        Ok(())
    }

    pub fn deserialize<R: Read>(reader: R) -> std::io::Result<Self> {
        let mut goalkeeper = Vec::new();
        let mut defender = Vec::new();
        let mut midfielder = Vec::new();
        let mut forward = Vec::new();

        let mut reader = csv::Reader::from_reader(reader);

        let entries = reader.deserialize();
        for entry in entries {
            let CsvEntry {
                last_name,
                first_name,
                position,
            } = entry?;

            let player = if let Some(first_name) = first_name {
                Player::new(last_name, first_name)
            } else {
                Player::new_with_single_name(last_name)
            };
            let position = PlayerPosition::from_str(position).unwrap();

            match position {
                PlayerPosition::Goalkeeper => goalkeeper.push(player),
                PlayerPosition::Defender => defender.push(player),
                PlayerPosition::Midfielder => midfielder.push(player),
                PlayerPosition::Forward => forward.push(player),
            }
        }

        Ok(Club {
            goalkeeper,
            defender,
            midfielder,
            forward,
        })
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct CsvEntry {
    last_name: String,
    first_name: Option<String>,
    position: String,
}
