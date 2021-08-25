use iced::{
    scrollable, Application, Clipboard, Command, Element, Length, Row, Scrollable, Settings,
};
use player::PlayerPaneData;
use team::TeamPaneData;

mod player;
mod team;

struct App {
    team_pane: TeamPane,
    player_pane: PlayerPane,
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
pub enum AppMessage {}

impl Application for App {
    type Executor = iced::executor::Default;
    type Flags = ();
    type Message = AppMessage;

    fn new(_flags: Self::Flags) -> (Self, Command<Self::Message>) {
        let team_pane = TeamPane {
            state: scrollable::State::new(),
            data: TeamPaneData::default(),
        };
        let player_pane = PlayerPane {
            state: scrollable::State::new(),
            data: PlayerPaneData::load(),
        };
        (
            App {
                team_pane,
                player_pane,
            },
            Command::none(),
        )
    }

    fn title(&self) -> String {
        "Kicker Manager".to_string()
    }

    fn update(&mut self, _message: Self::Message, _clip: &mut Clipboard) -> Command<Self::Message> {
        Command::none()
    }

    fn view(&mut self) -> Element<Self::Message> {
        let mut team_pane = Scrollable::new(&mut self.team_pane.state).width(Length::Fill);

        team_pane = self.team_pane.data.view(team_pane);

        let mut player_pane = Scrollable::new(&mut self.player_pane.state).width(Length::Fill);

        player_pane = self.player_pane.data.view(player_pane);

        Row::new().push(team_pane).push(player_pane).into()
    }
}

fn main() -> iced::Result {
    App::run(Settings::default())
}
