use serde::{Deserialize, Serialize};

use crate::Player;

#[derive(Debug)]
pub struct Bundesliga {
    pub clubs: Vec<Club>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Club {
    name: String,
    goalkeeper: Vec<Player>,
    defender: Vec<Player>,
    midfielder: Vec<Player>,
    forward: Vec<Player>,
}
