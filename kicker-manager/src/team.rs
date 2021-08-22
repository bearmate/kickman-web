#![allow(unused)]

use iced::{button, Button, Color, HorizontalAlignment, Length, Row, Scrollable, Text};

use kicker::manager::Team;
use kicker::{Player, PlayerPosition};

use crate::AppMessage;

#[derive(Default)]
pub struct TeamPaneData {
    pub goalkeeper: (button::State, Option<Player>),
    pub substitute_goalkeeper: (button::State, Option<Player>),
    pub defenders: [(button::State, Option<Player>); 3],
    pub substitute_defender: (button::State, Option<Player>),
    pub midfielder: [(button::State, Option<Player>); 5],
    pub substitute_midfielder: (button::State, Option<Player>),
    pub forward: [(button::State, Option<Player>); 2],
    pub substitute_forward: (button::State, Option<Player>),
}

impl TeamPaneData {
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
        substitute: bool,
        player: &Option<Player>,
        mut pane: Scrollable<'a, AppMessage>,
    ) -> Scrollable<'a, AppMessage> {
        let pos_text = match position {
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

        let row = Row::new().push(pos_text).padding(5);
        let button = Button::new(button, row).padding(5).width(Length::Fill);

        pane = pane.push(button);
        pane
    }

    pub fn view<'a>(
        &'a mut self,
        mut pane: Scrollable<'a, AppMessage>,
    ) -> Scrollable<'a, AppMessage> {
        pane = Self::view_player(
            &mut self.goalkeeper.0,
            PlayerPosition::Goalkeeper,
            false,
            &self.goalkeeper.1,
            pane,
        );
        pane = Self::view_player(
            &mut self.substitute_goalkeeper.0,
            PlayerPosition::Goalkeeper,
            true,
            &self.substitute_goalkeeper.1,
            pane,
        );

        for (ref mut button, ref player) in &mut self.defenders {
            pane = Self::view_player(button, PlayerPosition::Defender, false, player, pane);
        }
        pane = Self::view_player(
            &mut self.substitute_defender.0,
            PlayerPosition::Defender,
            true,
            &self.substitute_defender.1,
            pane,
        );

        for (ref mut button, ref player) in &mut self.midfielder {
            pane = Self::view_player(button, PlayerPosition::Midfielder, false, player, pane);
        }
        pane = Self::view_player(
            &mut self.substitute_midfielder.0,
            PlayerPosition::Midfielder,
            true,
            &self.substitute_midfielder.1,
            pane,
        );

        for (ref mut button, ref player) in &mut self.forward {
            pane = Self::view_player(button, PlayerPosition::Forward, false, player, pane);
        }
        pane = Self::view_player(
            &mut self.substitute_forward.0,
            PlayerPosition::Forward,
            true,
            &self.substitute_forward.1,
            pane,
        );

        pane
    }
}

impl From<Team> for TeamPaneData {
    fn from(team: Team) -> Self {
        let [d0, d1, d2] = team.defender;
        let [m0, m1, m2, m3, m4] = team.midfielder;
        let [f0, f1] = team.forward;

        TeamPaneData {
            goalkeeper: (button::State::new(), Some(team.goalkeeper)),
            substitute_goalkeeper: (button::State::new(), Some(team.substitute_goalkeeper)),
            defenders: [
                (button::State::new(), Some(d0)),
                (button::State::new(), Some(d1)),
                (button::State::new(), Some(d2)),
            ],
            substitute_defender: (button::State::new(), Some(team.substitute_defender)),
            midfielder: [
                (button::State::new(), Some(m0)),
                (button::State::new(), Some(m1)),
                (button::State::new(), Some(m2)),
                (button::State::new(), Some(m3)),
                (button::State::new(), Some(m4)),
            ],
            substitute_midfielder: (button::State::new(), Some(team.substitute_midfielder)),
            forward: [
                (button::State::new(), Some(f0)),
                (button::State::new(), Some(f1)),
            ],
            substitute_forward: (button::State::new(), Some(team.substitute_forward)),
        }
    }
}

#[derive(Default)] // TODO: load instead
struct PlayerPaneData {
    goalkeeper: Vec<(Player, usize)>,
    defender: Vec<(Player, usize)>,
    midfielder: Vec<(Player, usize)>,
    forward: Vec<(Player, usize)>,
}
