use std::path::Path;
use std::rc::Rc;

use iced::{
    scrollable, text_input, Application, Clipboard, Column, Command, Element, Length, Row,
    Scrollable, Settings, Text, TextInput,
};
use kicker_database::Database;
use kicker_game::{Player, Position};
use player::{PlayerData, PlayerPaneData};
use team::TeamPaneData;

mod player;
mod team;

struct App {
    search: (text_input::State, String),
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
    FocusSlot(Position, usize),
    UpdateSlot(Player),
    ManagerNameChanged(String),
    LeagueNameChanged(String),
    SearchChanged(String),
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

        let search = Default::default();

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
                search,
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
            AppMessage::SearchChanged(name) => {
                self.search.1 = name;
                self.player_pane
                    .data
                    .load(self.focus.map(|(pos, _)| pos), &self.search.1);
            }
            AppMessage::FocusSlot(pos, slot) => {
                self.focus = Some((pos.clone(), slot));
                self.player_pane
                    .data
                    .load(self.focus.map(|(pos, _)| pos), &self.search.1);
            }
            AppMessage::UpdateSlot(player) => {
                if let Some((pos, slot)) = &self.focus {
                    self.team_pane.data.update_slot(pos.clone(), *slot, player);
                }
            }
            AppMessage::ManagerNameChanged(name) => self.team_pane.data.update_manager_name(name),
            AppMessage::LeagueNameChanged(name) => self.team_pane.data.update_leage_name(name),
            AppMessage::Save => {
                self.team_pane.data.save();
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
                    .push(Text::new("Search:"))
                    .push(TextInput::new(
                        &mut self.search.0,
                        "Name",
                        &self.search.1,
                        AppMessage::SearchChanged,
                    )),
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
