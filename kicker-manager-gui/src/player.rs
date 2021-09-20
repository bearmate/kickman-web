use std::rc::Rc;

use iced::{button, Button, Length, Scrollable, Text};
use kicker_database::Database;
use kicker_game::{Player, Position};

use crate::AppMessage;

type ClubName = String;

pub struct PlayerData {
    goalkeeper: Vec<(Player, ClubName)>,
    defender: Vec<(Player, ClubName)>,
    midfielder: Vec<(Player, ClubName)>,
    forward: Vec<(Player, ClubName)>,
}

impl PlayerData {
    pub fn load(database: &Database) -> PlayerData {
        let mut data = PlayerData {
            goalkeeper: Vec::new(),
            defender: Vec::new(),
            midfielder: Vec::new(),
            forward: Vec::new(),
        };

        for (club, squad) in database.clubs() {
            for player in squad.goalkeeper() {
                data.goalkeeper.push((player.clone(), club.to_string()));
            }
            for player in squad.defender() {
                data.defender.push((player.clone(), club.to_string()));
            }
            for player in squad.midfielder() {
                data.midfielder.push((player.clone(), club.to_string()));
            }
            for player in squad.forward() {
                data.forward.push((player.clone(), club.to_string()));
            }
        }

        data.goalkeeper.sort();
        data.defender.sort();
        data.midfielder.sort();
        data.forward.sort();

        data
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

    pub fn load(&mut self, position: Option<Position>, _filter: &str) {
        self.player.clear();

        if let Some(position) = position {
            let player_list = match position {
                Position::Goalkeeper => &self.data.goalkeeper,
                Position::Defender => &self.data.defender,
                Position::Midfielder => &self.data.midfielder,
                Position::Forward => &self.data.forward,
            };

            for (p, _c) in player_list {
                self.player.push((button::State::new(), p.clone()));
            }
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
