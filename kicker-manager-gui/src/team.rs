#![allow(unused)]

use std::cell::RefCell;
use std::default;
use std::fs::{File, FileType, OpenOptions};
use std::path::{Path, PathBuf};

use iced::{
    button, pick_list, text_input, Button, Color, HorizontalAlignment, Length, PickList, Row,
    Scrollable, Space, Subscription, Text, TextInput,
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
    leagues: Vec<String>,
    rounds: Vec<String>,
    new_league: bool,

    league_picker: (pick_list::State<String>, Option<String>),
    league: (text_input::State, String),
    season: (text_input::State, String),
    season_round: (pick_list::State<String>, Option<String>),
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
    pub fn new(database: Database) -> TeamPaneData {
        let mut leagues = Vec::new();
        for league in database.leagues() {
            leagues.push(league.to_string());
        }
        leagues.push("<Neue Liga>".to_string());

        TeamPaneData {
            database: RefCell::new(database),
            leagues,
            rounds: vec!["Hinrunde".to_string(), "Rückrunde".to_string()],
            new_league: false,
            league_picker: Default::default(),
            league: Default::default(),
            season: (Default::default(), Season::current().to_string()),
            season_round: Default::default(),
            manager: Default::default(),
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

    pub fn update_league_picker(&mut self, selection: String) {
        self.new_league = selection == "<Neue Liga>";
        self.league_picker.1 = Some(selection);

        if !self.new_league {
            self.league.1 = String::new();
        }
    }

    pub fn update_manager_name(&mut self, name: String) {
        self.manager.1 = name;
    }

    pub fn update_leage_name(&mut self, name: String) {
        self.league.1 = name;
    }

    pub fn update_season(&mut self, season: String) {
        self.season.1 = season;
    }

    pub fn update_season_round(&mut self, round: String) {
        self.season_round.1 = Some(round);
    }

    pub fn save(&self) {
        let (league, manager, season, round) = self.team_id().unwrap();
        let mut database = self.database.borrow_mut();

        if !database.contains_league(&league) {
            database.insert_league(league.clone());
        }

        if database.contains_manager(&league, season, round, &manager) {
            database
                .remove_manager(&league, season, round, &manager)
                .expect("Failed to remove manager");
        }

        database
            .insert_manager(&league, season, round, manager, self.get_team().unwrap())
            .expect("Failed to add manager");
    }

    fn team_id(&self) -> Option<(String, String, Season, SeasonRound)> {
        if self.goalkeeper.1.is_none()
            || self.defenders.iter().all(|defender| defender.1.is_none())
            || self
                .midfielder
                .iter()
                .any(|midfielder| midfielder.1.is_none())
            || self.forward.iter().all(|forward| forward.1.is_none())
            || self.substitute_goalkeeper.1.is_none()
            || self.substitute_defender.1.is_none()
            || self.substitute_midfielder.1.is_none()
            || self.substitute_forward.1.is_none()
        {
            return None;
        }

        let manager = if self.manager.1.is_empty() {
            return None;
        } else {
            &self.manager.1
        };

        let league = if self.new_league {
            if self.league.1.is_empty() {
                return None;
            } else {
                &self.league.1
            }
        } else {
            self.league_picker.1.as_ref()?
        };

        let season: Season = if self.season.1.is_empty() {
            return None;
        } else {
            self.season.1.parse().ok()?
        };

        let season_round: SeasonRound = match self.season_round.1.as_ref()?.as_str() {
            "Hinrunde" => SeasonRound::First,
            "Rückrunde" => SeasonRound::Second,
            _ => unreachable!(),
        };

        Some((
            league.to_string(),
            manager.to_string(),
            season,
            season_round,
        ))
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
        let team_id = self.team_id();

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

        pane = pane.push(Space::with_height(Length::Units(20)));

        pane = pane.push(TextInput::new(
            &mut self.manager.0,
            "Manager",
            &self.manager.1,
            AppMessage::ManagerNameChanged,
        ));

        pane = pane.push(TextInput::new(
            &mut self.season.0,
            "Season",
            &self.season.1,
            AppMessage::SeasonChanged,
        ));

        pane = pane.push(
            PickList::new(
                &mut self.season_round.0,
                &self.rounds,
                self.season_round.1.clone(),
                AppMessage::SeasonRoundChanged,
            )
            .width(Length::Fill),
        );

        pane = pane.push(
            PickList::new(
                &mut self.league_picker.0,
                &self.leagues,
                self.league_picker.1.clone(),
                AppMessage::LeagueSelectionChanged,
            )
            .width(Length::Fill),
        );

        if self.new_league {
            pane = pane.push(TextInput::new(
                &mut self.league.0,
                "Liga",
                &self.league.1,
                AppMessage::LeagueNameChanged,
            ));
        }

        if let Some((league, manager, season, round)) = team_id {
            let button = if self
                .database
                .borrow()
                .contains_manager(&league, season, round, &manager)
            {
                Button::new(&mut self.save, Text::new("Überschreiben"))
            } else {
                Button::new(&mut self.save, Text::new("Speichern"))
            };
            let button = button.on_press(AppMessage::Save);

            pane = pane.push(button);
        }

        pane
    }
}
