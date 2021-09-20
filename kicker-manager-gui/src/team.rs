#![allow(unused)]

use std::cell::RefCell;
use std::default;
use std::fs::{File, FileType, OpenOptions};
use std::path::{Path, PathBuf};

use iced::{
    button, text_input, Button, Color, HorizontalAlignment, Length, Row, Scrollable, Subscription,
    Text, TextInput,
};
use kicker_database::Database;
use kicker_game::manager::{ManagerTeam, ManagerTeamSubstitutes};
use kicker_game::{Player, Position, Season, SeasonRound};

use crate::AppMessage;

type ClubName = String;

struct ButtonHighlightStyle;

impl button::StyleSheet for ButtonHighlightStyle {
    fn active(&self) -> button::Style {
        button::Style {
            border_color: Color::from_rgb8(0, 128, 0),
            ..Default::default()
        }
    }
}

pub struct TeamPaneData {
    database: RefCell<Database>,

    manager: (text_input::State, String),
    league: (text_input::State, String),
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
    pub fn new(database: Database) -> TeamPaneData {
        TeamPaneData {
            database: RefCell::new(database),
            manager: Default::default(),
            league: Default::default(),
            save: Default::default(),
            goalkeeper: Default::default(),
            substitute_goalkeeper: Default::default(),
            defenders: Default::default(),
            substitute_defender: Default::default(),
            midfielder: Default::default(),
            substitute_midfielder: Default::default(),
            forward: Default::default(),
            substitute_forward: Default::default(),
        }
    }

    pub fn update_manager_name(&mut self, name: String) {
        self.manager.1 = name;
    }

    pub fn update_leage_name(&mut self, name: String) {
        self.league.1 = name;
    }

    pub fn save(&self) {
        let mut database = self.database.borrow_mut();

        if !database.contains_league(&self.league.1) {
            database.insert_league(self.league.1.clone());
        }

        database
            .insert_manager(
                &self.league.1,
                Season::new(2021).unwrap(),
                SeasonRound::First,
                self.manager.1.clone(),
                self.get_team().unwrap(),
            )
            .expect("Failed to add manager");
    }

    fn is_valid(&self) -> bool {
        !self.manager.1.is_empty()
            && !self.league.1.is_empty()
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

    pub fn update_slot(&mut self, pos: Position, slot: usize, player: Player) {
        match pos {
            Position::Goalkeeper => self.update_goalkeeper(slot, player),
            Position::Defender => self.update_defender(slot, player),
            Position::Midfielder => self.update_midfielder(slot, player),
            Position::Forward => self.update_forward(slot, player),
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

    pub fn get_team(&self) -> Option<ManagerTeam> {
        let substitutes = ManagerTeamSubstitutes {
            goalkeeper: self.substitute_goalkeeper.1.clone()?,
            defender: self.substitute_defender.1.clone()?,
            midfielder: self.substitute_midfielder.1.clone()?,
            forward: self.substitute_forward.1.clone()?,
        };
        let team = ManagerTeam {
            goalkeeper: self.goalkeeper.1.clone()?,
            defender: [
                self.defenders[0].1.clone()?,
                self.defenders[1].1.clone()?,
                self.defenders[2].1.clone()?,
            ],
            midfielder: [
                self.midfielder[0].1.clone()?,
                self.midfielder[1].1.clone()?,
                self.midfielder[2].1.clone()?,
                self.midfielder[3].1.clone()?,
                self.midfielder[4].1.clone()?,
            ],
            forward: [self.forward[0].1.clone()?, self.forward[1].1.clone()?],
            substitutes,
        };
        Some(team)
    }

    pub fn view_player<'a>(
        button: &'a mut button::State,
        position: Position,
        slot: usize,
        substitute: bool,
        player: &Option<Player>,
        focus: bool,
        mut pane: Scrollable<'a, AppMessage>,
    ) -> Scrollable<'a, AppMessage> {
        let pos_text = match &position {
            Position::Goalkeeper => "TW",
            Position::Defender => "DEF",
            Position::Midfielder => "MIT",
            Position::Forward => "ST",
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
        focus: Option<(Position, usize)>,
        mut pane: Scrollable<'a, AppMessage>,
    ) -> Scrollable<'a, AppMessage> {
        let is_valid = self.is_valid();

        pane = Self::view_player(
            &mut self.goalkeeper.0,
            Position::Goalkeeper,
            0,
            false,
            &self.goalkeeper.1,
            matches!(focus, Some((Position::Goalkeeper, 0))),
            pane,
        );
        pane = Self::view_player(
            &mut self.substitute_goalkeeper.0,
            Position::Goalkeeper,
            1,
            true,
            &self.substitute_goalkeeper.1,
            matches!(focus, Some((Position::Goalkeeper, 1))),
            pane,
        );

        for (slot, (button, ref player)) in self.defenders.iter_mut().enumerate() {
            pane = Self::view_player(
                button,
                Position::Defender,
                slot,
                false,
                player,
                matches!(focus, Some((Position::Defender, x)) if x == slot),
                pane,
            );
        }
        pane = Self::view_player(
            &mut self.substitute_defender.0,
            Position::Defender,
            3,
            true,
            &self.substitute_defender.1,
            matches!(focus, Some((Position::Defender, 3))),
            pane,
        );

        for (slot, (button, ref player)) in self.midfielder.iter_mut().enumerate() {
            pane = Self::view_player(
                button,
                Position::Midfielder,
                slot,
                false,
                player,
                matches!(focus, Some((Position::Midfielder, x)) if x == slot),
                pane,
            );
        }
        pane = Self::view_player(
            &mut self.substitute_midfielder.0,
            Position::Midfielder,
            5,
            true,
            &self.substitute_midfielder.1,
            matches!(focus, Some((Position::Midfielder, 5))),
            pane,
        );

        for (slot, (button, ref player)) in self.forward.iter_mut().enumerate() {
            pane = Self::view_player(
                button,
                Position::Forward,
                slot,
                false,
                player,
                matches!(focus, Some((Position::Forward, x)) if x == slot),
                pane,
            );
        }
        pane = Self::view_player(
            &mut self.substitute_forward.0,
            Position::Forward,
            2,
            true,
            &self.substitute_forward.1,
            matches!(focus, Some((Position::Forward, 2))),
            pane,
        );

        pane = pane
            .push(
                Row::new()
                    .padding(5)
                    .push(Text::new("League:"))
                    .push(TextInput::new(
                        &mut self.league.0,
                        "Name",
                        &self.league.1,
                        AppMessage::LeagueNameChanged,
                    )),
            )
            .push(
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
