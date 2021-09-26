use std::path::Path;
use std::rc::Rc;

use iced::{
    button, scrollable, text_input, Application, Button, Clipboard, Column, Command, Element,
    Length, Row, Scrollable, Settings, Text, TextInput,
};
use kicker_database::Database;
use kicker_game::{Player, Position};
use player::{PlayerData, PlayerPaneData};
use team::TeamPaneData;

mod player;
mod team;

#[derive(Debug, Clone)]
pub enum SearchElement {
    FirstName,
    LastName,
}

struct App {
    search_name: (text_input::State, String),
    search_first_name: (text_input::State, String),
    add_custom_player: button::State,
    team_pane: TeamPane,
    player_pane: PlayerPane,
    focus: Option<(Position, usize)>,
    _player_data: Rc<PlayerData>,
}

struct TeamPane {
    state: scrollable::State,
    data: TeamPaneData,
}

struct PlayerPane {
    state: scrollable::State,
    data: PlayerPaneData,
}

#[derive(Debug, Clone)]
pub enum AppMessage {
    AddCustomPlayer,
    FocusSlot(Position, usize),
    UpdateSlot(Player),
    ManagerNameChanged(String),
    LeagueNameChanged(String),
    LeagueSelectionChanged(String),
    SearchChanged(String, SearchElement),
    SeasonChanged(String),
    SeasonRoundChanged(String),
    Save,
}

impl Application for App {
    type Executor = iced::executor::Default;
    type Flags = ();
    type Message = AppMessage;

    fn new(_flags: Self::Flags) -> (Self, Command<Self::Message>) {
        let database_path = if Path::new("./data").exists() {
            Path::new("./data")
        } else if Path::new("./../data").exists() {
            Path::new("./../data")
        } else {
            panic!("Could not find database");
        };

        let database = Database::init(database_path).expect("Failed to open database");

        let player_data = Rc::new(PlayerData::load(&database));

        let search: (text_input::State, String) = Default::default();

        let team_pane = TeamPane {
            state: scrollable::State::new(),
            data: TeamPaneData::new(database),
        };
        let player_pane = PlayerPane {
            state: scrollable::State::new(),
            data: PlayerPaneData::new(player_data.clone()),
        };

        (
            App {
                search_name: search.clone(),
                search_first_name: search,
                add_custom_player: Default::default(),
                team_pane,
                player_pane,
                focus: None,
                _player_data: player_data,
            },
            Command::none(),
        )
    }

    fn title(&self) -> String {
        "Kicker Manager".to_string()
    }

    fn update(&mut self, message: Self::Message, _clip: &mut Clipboard) -> Command<Self::Message> {
        match message {
            AppMessage::SearchChanged(name, search) => {
                match search {
                    SearchElement::LastName => self.search_name.1 = name,
                    SearchElement::FirstName => self.search_first_name.1 = name,
                }
                self.player_pane.data.load(
                    self.focus.map(|(pos, _)| pos),
                    &self.search_name.1,
                    &self.search_first_name.1,
                );
            }
            AppMessage::FocusSlot(pos, slot) => {
                if self.focus != Some((pos, slot)) {
                    self.search_first_name.1 = String::new();
                    self.search_name.1 = String::new();
                    if self.focus.map(|(pos, _)| pos) != Some(pos) {
                        self.player_pane.state.snap_to(0.0)
                    }

                    self.focus = Some((pos, slot));
                    self.player_pane.data.load(
                        self.focus.map(|(pos, _)| pos),
                        &self.search_name.1,
                        &self.search_first_name.1,
                    );
                }
            }
            AppMessage::UpdateSlot(player) => {
                if let Some((pos, slot)) = &self.focus {
                    self.team_pane.data.update_slot(*pos, *slot, player);
                }
            }
            AppMessage::ManagerNameChanged(name) => self.team_pane.data.update_manager_name(name),
            AppMessage::LeagueNameChanged(name) => self.team_pane.data.update_leage_name(name),
            AppMessage::Save => {
                self.team_pane.data.save();
            }
            AppMessage::SeasonChanged(season) => self.team_pane.data.update_season(season),
            AppMessage::SeasonRoundChanged(round) => self.team_pane.data.update_season_round(round),
            AppMessage::LeagueSelectionChanged(league) => {
                self.team_pane.data.update_league_picker(league)
            }
            AppMessage::AddCustomPlayer => {
                if !self.search_name.1.is_empty() {
                    let name = self.search_name.1.clone();
                    let first_name = if self.search_first_name.1.is_empty() {
                        None
                    } else {
                        Some(self.search_first_name.1.clone())
                    };

                    let player = Player::new(name, first_name);
                    if let Some((pos, slot)) = &self.focus {
                        self.team_pane.data.update_slot(*pos, *slot, player)
                    }
                }
            }
        }
        Command::none()
    }

    fn view(&mut self) -> Element<Self::Message> {
        let mut team_pane = Scrollable::new(&mut self.team_pane.state).width(Length::Fill);

        team_pane = self.team_pane.data.view(self.focus.clone(), team_pane);

        let mut right_pane = Column::new()
            .width(Length::Fill)
            .height(Length::Shrink)
            .push(
                Row::new()
                    .padding(5)
                    .spacing(5)
                    .push(TextInput::new(
                        &mut self.search_name.0,
                        "Name",
                        &self.search_name.1,
                        |s| AppMessage::SearchChanged(s, SearchElement::LastName),
                    ))
                    .push(TextInput::new(
                        &mut self.search_first_name.0,
                        "Vorname",
                        &self.search_first_name.1,
                        |s| AppMessage::SearchChanged(s, SearchElement::FirstName),
                    ))
                    .push(
                        Button::new(&mut self.add_custom_player, Text::new("+"))
                            .width(Length::Shrink)
                            .height(Length::Shrink)
                            .on_press(AppMessage::AddCustomPlayer),
                    ),
            );

        let mut player_pane = Scrollable::new(&mut self.player_pane.state).width(Length::Fill);

        player_pane = self.player_pane.data.view(player_pane);
        right_pane = right_pane.push(player_pane);

        Row::new().push(team_pane).push(right_pane).into()
    }
}

fn main() -> iced::Result {
    App::run(Settings::default())
}
