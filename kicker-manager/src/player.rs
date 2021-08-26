use std::fs::File;
use std::path::Path;
use std::rc::Rc;

use iced::{button, Button, Length, Scrollable, Text};
use kicker::club::{Club, ClubName};
use kicker::{Player, PlayerPosition};

use crate::AppMessage;

pub struct PlayerData {
    goalkeeper: Vec<(Player, ClubName)>,
    defender: Vec<(Player, ClubName)>,
    midfielder: Vec<(Player, ClubName)>,
    forward: Vec<(Player, ClubName)>,
}

impl PlayerData {
    pub fn load() -> PlayerData {
        let mut data = PlayerData {
            goalkeeper: Vec::new(),
            defender: Vec::new(),
            midfielder: Vec::new(),
            forward: Vec::new(),
        };

        let _ = data._load();
        data
    }

    fn _load(&mut self) -> std::result::Result<(), Box<dyn std::error::Error>> {
        let dir = std::fs::read_dir("./data/clubs/")?;

        for file in dir {
            let file = file?;
            if !file.file_type()?.is_file() {
                continue;
            }

            let file = file.path();
            let _ = self.load_file(&file);
        }

        self.goalkeeper.sort();
        self.defender.sort();
        self.midfielder.sort();
        self.forward.sort();

        Ok(())
    }

    fn load_file(&mut self, path: &Path) -> std::result::Result<bool, Box<dyn std::error::Error>> {
        if !matches!(path.extension(), Some(ext) if ext == "csv") {
            return Ok(false);
        }
        let stem = match path.file_stem() {
            Some(stem) => stem.to_string_lossy().to_string(),
            None => return Ok(false),
        };

        let club_name = ClubName::new(stem);

        let file = File::open(path)?;
        let Club {
            goalkeeper,
            defender,
            midfielder,
            forward,
        } = Club::deserialize(file)?;

        for player in goalkeeper {
            self.goalkeeper.push((player, club_name.clone()));
        }
        for player in defender {
            self.defender.push((player, club_name.clone()));
        }
        for player in midfielder {
            self.midfielder.push((player, club_name.clone()));
        }
        for player in forward {
            self.forward.push((player, club_name.clone()));
        }

        Ok(true)
    }
}

pub struct PlayerPaneData {
    player: Vec<(button::State, Player)>,
    data: Rc<PlayerData>,
}

impl PlayerPaneData {
    pub fn new(data: Rc<PlayerData>) -> PlayerPaneData {
        PlayerPaneData {
            player: Vec::new(),
            data,
        }
    }

    pub fn load(&mut self, position: PlayerPosition) {
        self.player.clear();

        let player_list = match position {
            PlayerPosition::Goalkeeper => &self.data.goalkeeper,
            PlayerPosition::Defender => &self.data.defender,
            PlayerPosition::Midfielder => &self.data.midfielder,
            PlayerPosition::Forward => &self.data.forward,
        };

        for (p, _c) in player_list {
            self.player.push((button::State::new(), p.clone()));
        }
    }

    pub fn view<'a>(
        &'a mut self,
        mut pane: Scrollable<'a, AppMessage>,
    ) -> Scrollable<'a, AppMessage> {
        for (ref mut button, ref player) in &mut self.player {
            let button = Button::new(button, Text::new(player.name()))
                .padding(10)
                .width(Length::Fill)
                .on_press(AppMessage::UpdateSlot(player.clone()));
            pane = pane.push(button);
        }
        pane
    }
}
