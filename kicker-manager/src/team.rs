#![allow(unused)]

use std::fs::{File, FileType, OpenOptions};
use std::path::Path;

use iced::{
    button, text_input, Button, Color, HorizontalAlignment, Length, Row, Scrollable, Subscription,
    Text, TextInput,
};
use kicker::club::{Club, ClubName};
use kicker::manager::Team;
use kicker::{Player, PlayerPosition};

use crate::AppMessage;

struct ButtonHighlightStyle;

impl button::StyleSheet for ButtonHighlightStyle {
    fn active(&self) -> button::Style {
        button::Style {
            border_color: Color::from_rgb8(0, 128, 0),
            ..Default::default()
        }
    }
}

#[derive(Default)]
pub struct TeamPaneData {
    manager: (text_input::State, String),
    save: button::State,

    goalkeeper: (button::State, Option<Player>),
    substitute_goalkeeper: (button::State, Option<Player>),
    defenders: [(button::State, Option<Player>); 3],
    substitute_defender: (button::State, Option<Player>),
    midfielder: [(button::State, Option<Player>); 5],
    substitute_midfielder: (button::State, Option<Player>),
    forward: [(button::State, Option<Player>); 2],
    substitute_forward: (button::State, Option<Player>),
}

impl TeamPaneData {
    pub fn update_manager_name(&mut self, name: String) {
        self.manager.1 = name;
    }

    pub fn save(&self) {
        let file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(format!(
                "./data/manager/{}_2021-22-winter.json",
                self.manager.1
            ))
            .expect("Failed to create manager file");

        let team = self.get_team().unwrap();
        team.serialize(file)
            .expect("Failed to write to manager file");
    }

    fn is_valid(&self) -> bool {
        !self.manager.1.is_empty()
            && self.goalkeeper.1.is_some()
            && self.defenders.iter().all(|defender| defender.1.is_some())
            && self
                .midfielder
                .iter()
                .all(|midfielder| midfielder.1.is_some())
            && self.forward.iter().all(|forward| forward.1.is_some())
            && self.substitute_goalkeeper.1.is_some()
            && self.substitute_defender.1.is_some()
            && self.substitute_midfielder.1.is_some()
            && self.substitute_forward.1.is_some()
    }

    pub fn update_slot(&mut self, pos: PlayerPosition, slot: usize, player: Player) {
        match pos {
            PlayerPosition::Goalkeeper => self.update_goalkeeper(slot, player),
            PlayerPosition::Defender => self.update_defender(slot, player),
            PlayerPosition::Midfielder => self.update_midfielder(slot, player),
            PlayerPosition::Forward => self.update_forward(slot, player),
        }
    }

    fn update_goalkeeper(&mut self, slot: usize, player: Player) {
        match slot {
            0 => self.goalkeeper.1 = Some(player),
            1 => self.substitute_goalkeeper.1 = Some(player),
            _ => eprintln!("WARNING: Attempted to update goalkeeper slot {}", slot),
        }
    }

    fn update_defender(&mut self, slot: usize, player: Player) {
        match slot {
            0..=2 => self.defenders[slot].1 = Some(player),
            3 => self.substitute_defender.1 = Some(player),
            _ => eprintln!("WARNING: Attempted to update defender slot {}", slot),
        }
    }

    fn update_midfielder(&mut self, slot: usize, player: Player) {
        match slot {
            0..=4 => self.midfielder[slot].1 = Some(player),
            5 => self.substitute_midfielder.1 = Some(player),
            _ => eprintln!("WARNING: Attempted to update midfielder slot {}", slot),
        }
    }

    fn update_forward(&mut self, slot: usize, player: Player) {
        match slot {
            0..=1 => self.forward[slot].1 = Some(player),
            2 => self.substitute_forward.1 = Some(player),
            _ => eprintln!("WARNING: Attempted to update forward slot {}", slot),
        }
    }

    pub fn get_team(&self) -> Option<Team> {
        Some(Team {
            goalkeeper: self.goalkeeper.1.clone()?,
            substitute_goalkeeper: self.substitute_goalkeeper.1.clone()?,
            defender: [
                self.defenders[0].1.clone()?,
                self.defenders[1].1.clone()?,
                self.defenders[2].1.clone()?,
            ],
            substitute_defender: self.substitute_defender.1.clone()?,
            midfielder: [
                self.midfielder[0].1.clone()?,
                self.midfielder[1].1.clone()?,
                self.midfielder[2].1.clone()?,
                self.midfielder[3].1.clone()?,
                self.midfielder[4].1.clone()?,
            ],
            substitute_midfielder: self.substitute_midfielder.1.clone()?,
            forward: [self.forward[0].1.clone()?, self.forward[1].1.clone()?],
            substitute_forward: self.substitute_forward.1.clone()?,
        })
    }

    pub fn view_player<'a>(
        button: &'a mut button::State,
        position: PlayerPosition,
        slot: usize,
        substitute: bool,
        player: &Option<Player>,
        focus: bool,
        mut pane: Scrollable<'a, AppMessage>,
    ) -> Scrollable<'a, AppMessage> {
        let pos_text = match &position {
            PlayerPosition::Goalkeeper => "TW",
            PlayerPosition::Defender => "DEF",
            PlayerPosition::Midfielder => "MIT",
            PlayerPosition::Forward => "ST",
        };
        let pos_text = Text::new(pos_text)
            .color(if !substitute {
                Color::from_rgb8(0, 0, 255)
            } else {
                Color::from_rgb8(128, 0, 0)
            })
            .horizontal_alignment(HorizontalAlignment::Center)
            .width(Length::Units(50));

        let mut row = Row::new().push(pos_text).padding(5);

        if let Some(player) = player {
            row = row.push(Text::new(player.name()));
        }

        let mut button = Button::new(button, row)
            .padding(5)
            .width(Length::Fill)
            .on_press(AppMessage::FocusSlot(position, slot));

        if focus {
            button = button.style(ButtonHighlightStyle);
        }

        pane = pane.push(button);
        pane
    }

    pub fn view<'a>(
        &'a mut self,
        focus: Option<(PlayerPosition, usize)>,
        mut pane: Scrollable<'a, AppMessage>,
    ) -> Scrollable<'a, AppMessage> {
        let is_valid = self.is_valid();

        pane = Self::view_player(
            &mut self.goalkeeper.0,
            PlayerPosition::Goalkeeper,
            0,
            false,
            &self.goalkeeper.1,
            matches!(focus, Some((PlayerPosition::Goalkeeper, 0))),
            pane,
        );
        pane = Self::view_player(
            &mut self.substitute_goalkeeper.0,
            PlayerPosition::Goalkeeper,
            1,
            true,
            &self.substitute_goalkeeper.1,
            matches!(focus, Some((PlayerPosition::Goalkeeper, 1))),
            pane,
        );

        for (slot, (button, ref player)) in self.defenders.iter_mut().enumerate() {
            pane = Self::view_player(
                button,
                PlayerPosition::Defender,
                slot,
                false,
                player,
                matches!(focus, Some((PlayerPosition::Defender, x)) if x == slot),
                pane,
            );
        }
        pane = Self::view_player(
            &mut self.substitute_defender.0,
            PlayerPosition::Defender,
            3,
            true,
            &self.substitute_defender.1,
            matches!(focus, Some((PlayerPosition::Defender, 3))),
            pane,
        );

        for (slot, (button, ref player)) in self.midfielder.iter_mut().enumerate() {
            pane = Self::view_player(
                button,
                PlayerPosition::Midfielder,
                slot,
                false,
                player,
                matches!(focus, Some((PlayerPosition::Midfielder, x)) if x == slot),
                pane,
            );
        }
        pane = Self::view_player(
            &mut self.substitute_midfielder.0,
            PlayerPosition::Midfielder,
            5,
            true,
            &self.substitute_midfielder.1,
            matches!(focus, Some((PlayerPosition::Midfielder, 5))),
            pane,
        );

        for (slot, (button, ref player)) in self.forward.iter_mut().enumerate() {
            pane = Self::view_player(
                button,
                PlayerPosition::Forward,
                slot,
                false,
                player,
                matches!(focus, Some((PlayerPosition::Forward, x)) if x == slot),
                pane,
            );
        }
        pane = Self::view_player(
            &mut self.substitute_forward.0,
            PlayerPosition::Forward,
            2,
            true,
            &self.substitute_forward.1,
            matches!(focus, Some((PlayerPosition::Forward, 2))),
            pane,
        );

        pane = pane.push(
            Row::new()
                .padding(5)
                .push(Text::new("Manager:"))
                .push(TextInput::new(
                    &mut self.manager.0,
                    "Name",
                    &self.manager.1,
                    AppMessage::ManagerNameChanged,
                )),
        );

        if is_valid {
            pane = pane
                .push(Button::new(&mut self.save, Text::new("Save")).on_press(AppMessage::Save));
        }

        pane
    }
}
