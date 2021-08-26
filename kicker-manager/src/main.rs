use std::rc::Rc;

use iced::{
    scrollable, Application, Clipboard, Command, Element, Length, Row, Scrollable, Settings,
};
use kicker::{Player, PlayerPosition};
use player::{PlayerData, PlayerPaneData};
use team::TeamPaneData;

mod player;
mod team;

struct App {
    team_pane: TeamPane,
    player_pane: PlayerPane,
    focus: Option<(PlayerPosition, usize)>,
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
    FocusSlot(PlayerPosition, usize),
    UpdateSlot(Player),
    ManagerNameChanged(String),
    Save,
}

impl Application for App {
    type Executor = iced::executor::Default;
    type Flags = ();
    type Message = AppMessage;

    fn new(_flags: Self::Flags) -> (Self, Command<Self::Message>) {
        let player_data = Rc::new(PlayerData::load());

        let team_pane = TeamPane {
            state: scrollable::State::new(),
            data: TeamPaneData::default(),
        };
        let player_pane = PlayerPane {
            state: scrollable::State::new(),
            data: PlayerPaneData::new(player_data.clone()),
        };
        (
            App {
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
            AppMessage::FocusSlot(pos, slot) => {
                self.focus = Some((pos.clone(), slot));
                self.player_pane.data.load(pos);
            }
            AppMessage::UpdateSlot(player) => {
                if let Some((pos, slot)) = &self.focus {
                    self.team_pane.data.update_slot(pos.clone(), *slot, player);
                }
            }
            AppMessage::ManagerNameChanged(name) => self.team_pane.data.update_manager_name(name),
            AppMessage::Save => {
                self.team_pane.data.save();
            }
        }
        Command::none()
    }

    fn view(&mut self) -> Element<Self::Message> {
        let mut team_pane = Scrollable::new(&mut self.team_pane.state).width(Length::Fill);

        team_pane = self.team_pane.data.view(self.focus.clone(), team_pane);

        let mut player_pane = Scrollable::new(&mut self.player_pane.state).width(Length::Fill);

        player_pane = self.player_pane.data.view(player_pane);

        Row::new().push(team_pane).push(player_pane).into()
    }
}

fn main() -> iced::Result {
    App::run(Settings::default())
}
