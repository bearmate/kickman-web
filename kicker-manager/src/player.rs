use iced::{button, Button, Length, Scrollable, Text};
use kicker::Player;

use crate::AppMessage;

pub struct PlayerPaneData {
    player: Vec<(button::State, Player)>,
}

impl PlayerPaneData {
    pub fn load() -> PlayerPaneData {
        let mut player = Vec::new();

        for i in 1..100 {
            player.push((
                button::State::new(),
                Player::new(format!("{} last_name", i).as_str(), "first_name"),
            ));
        }

        PlayerPaneData { player }
    }

    pub fn view<'a>(
        &'a mut self,
        mut pane: Scrollable<'a, AppMessage>,
    ) -> Scrollable<'a, AppMessage> {
        for (ref mut button, ref player) in &mut self.player {
            let button = Button::new(button, Text::new(player.name()))
                .padding(10)
                .width(Length::Fill);
            pane = pane.push(button);
        }
        pane
    }
}
