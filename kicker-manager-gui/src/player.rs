use std::rc::Rc;

use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;
use iced::{button, Button, Column, Length, Scrollable, Text};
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
    player: Vec<(button::State, Player, String)>,
    data: Rc<PlayerData>,
    matcher: SkimMatcherV2,
}

impl PlayerPaneData {
    pub fn new(data: Rc<PlayerData>) -> PlayerPaneData {
        PlayerPaneData {
            player: Vec::new(),
            data,
            matcher: SkimMatcherV2::default().ignore_case().use_cache(true),
        }
    }

    pub fn load(&mut self, position: Option<Position>, name_filter: &str, first_name_filter: &str) {
        self.player.clear();

        if let Some(position) = position {
            let player_list = match position {
                Position::Goalkeeper => &self.data.goalkeeper,
                Position::Defender => &self.data.defender,
                Position::Midfielder => &self.data.midfielder,
                Position::Forward => &self.data.forward,
            };

            for (p, c) in player_list {
                if matches!(
                    self.matcher.fuzzy_match(p.last_name(), name_filter),
                    Some(_)
                ) && matches!(
                    self.matcher
                        .fuzzy_match(p.first_name().unwrap_or(""), first_name_filter),
                    Some(_)
                ) {
                    self.player
                        .push((button::State::new(), p.clone(), c.clone()));
                }
            }
        }
    }

    pub fn view<'a>(
        &'a mut self,
        mut pane: Scrollable<'a, AppMessage>,
    ) -> Scrollable<'a, AppMessage> {
        for (ref mut button, ref player, ref club) in &mut self.player {
            let button = Button::new(
                button,
                Column::new()
                    .padding(5)
                    .push(Text::new(player.name()))
                    .push(Text::new(club.to_string())),
            )
            .padding(10)
            .width(Length::Fill)
            .on_press(AppMessage::UpdateSlot(player.clone()));
            pane = pane.push(button);
        }
        pane
    }
}
