use std::collections::BTreeMap;
use std::fmt;
use std::io::{Read, Write};

use serde::{Deserialize, Serialize};

pub mod club;
pub mod manager;

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub struct Player {
    last_name: String,
    first_name: Option<String>,
}

impl Player {
    pub fn new<S: AsRef<str>>(last_name: S, first_name: S) -> Player {
        Player {
            last_name: last_name.as_ref().to_string(),
            first_name: Some(first_name.as_ref().to_string()),
        }
    }

    pub fn new_with_single_name<S: AsRef<str>>(name: S) -> Player {
        Player {
            last_name: name.as_ref().to_string(),
            first_name: None,
        }
    }

    pub fn name(&self) -> String {
        let mut name = self.last_name.clone();
        if let Some(ref first_name) = self.first_name {
            name += ", ";
            name += &first_name;
        }
        name
    }

    pub fn last_name(&self) -> &str {
        &self.last_name
    }

    pub fn first_name(&self) -> Option<&str> {
        self.first_name.as_deref()
    }
}

impl fmt::Display for Player {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PlayerGrade {
    points: usize,
}

impl PlayerGrade {
    pub fn zero() -> PlayerGrade {
        Self::from_points(0).unwrap()
    }

    pub fn is_zero(&self) -> bool {
        self.points == 0
    }

    pub fn from_points(points: usize) -> Option<PlayerGrade> {
        if points > 11 {
            None
        } else {
            Some(PlayerGrade { points })
        }
    }

    pub fn from_grade(grade: f32) -> Option<PlayerGrade> {
        if grade < 1.0 || grade > 6.0 {
            return None;
        }

        let integer_part = grade.trunc() as usize;
        let fract = grade.fract();
        if fract != 0.0 && fract != 0.5 {
            return None;
        }
        let half_grade = fract == 0.5;

        let mut points = (7 - integer_part) * 2 - 1;
        if half_grade {
            points -= 1;
        }

        debug_assert!(points != 0);

        Self::from_points(points)
    }

    pub fn grade(&self) -> Option<f32> {
        if self.is_zero() {
            None
        } else {
            Some(6.0 - (0.5 * (self.points - 1) as f32))
        }
    }

    pub fn points(&self) -> usize {
        self.points
    }
}

impl fmt::Display for PlayerGrade {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let grade = self.grade();
        if let Some(grade) = grade {
            write!(f, "{:.1}", grade)
        } else {
            write!(f, "-")
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PlayerPosition {
    Goalkeeper,
    Defender,
    Midfielder,
    Forward,
}

impl PlayerPosition {
    pub fn to_str(&self) -> &'static str {
        match self {
            Self::Goalkeeper => "Goalkeeper",
            Self::Defender => "Defender",
            Self::Midfielder => "Midfielder",
            Self::Forward => "Forward",
        }
    }

    pub fn from_str<S: AsRef<str>>(s: S) -> Option<PlayerPosition> {
        match s.as_ref() {
            "Goalkeeper" => Some(Self::Goalkeeper),
            "Defender" => Some(Self::Defender),
            "Midfielder" => Some(Self::Midfielder),
            "Forward" => Some(Self::Forward),
            _ => None,
        }
    }
}

impl std::fmt::Display for PlayerPosition {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.to_str())
    }
}

#[derive(Clone, Debug)]
pub struct PlayerGoals {
    goals: usize,
}

impl PlayerGoals {
    pub fn new(goals: usize) -> PlayerGoals {
        PlayerGoals { goals }
    }

    pub fn zero() -> PlayerGoals {
        Self::new(0)
    }

    pub fn goals(&self) -> usize {
        self.goals
    }
}

impl fmt::Display for PlayerGoals {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.goals)
    }
}

impl Into<usize> for PlayerGoals {
    fn into(self) -> usize {
        self.goals()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PlayerCards {
    card: bool,
}

impl PlayerCards {
    pub fn new(cards: usize) -> Option<PlayerCards> {
        if cards > 1 {
            None
        } else {
            Some(PlayerCards { card: cards == 1 })
        }
    }

    pub fn no() -> PlayerCards {
        PlayerCards::new(0).unwrap()
    }

    pub fn yes() -> PlayerCards {
        PlayerCards::new(1).unwrap()
    }

    pub fn card(&self) -> bool {
        self.card
    }

    pub fn cards(&self) -> usize {
        if self.card {
            1
        } else {
            0
        }
    }
}

impl fmt::Display for PlayerCards {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.cards())
    }
}

impl Into<usize> for PlayerCards {
    fn into(self) -> usize {
        self.cards()
    }
}

#[derive(Clone, Debug)]
pub struct PlayerAssessment {
    pub position: Option<PlayerPosition>,
    pub grade: PlayerGrade,
    pub goals: PlayerGoals,
    pub yr_cards: PlayerCards,
    pub red_cards: PlayerCards,
}

impl PlayerAssessment {
    pub fn empty_with_position(position: PlayerPosition) -> PlayerAssessment {
        PlayerAssessment {
            position: Some(position),
            grade: PlayerGrade::zero(),
            goals: PlayerGoals::zero(),
            yr_cards: PlayerCards::no(),
            red_cards: PlayerCards::no(),
        }
    }

    pub fn empty() -> PlayerAssessment {
        PlayerAssessment {
            position: None,
            grade: PlayerGrade::zero(),
            goals: PlayerGoals::zero(),
            yr_cards: PlayerCards::no(),
            red_cards: PlayerCards::no(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct MatchdayAssessment {
    assessments: BTreeMap<Player, PlayerAssessment>,
}

impl MatchdayAssessment {
    pub fn new() -> MatchdayAssessment {
        MatchdayAssessment {
            assessments: BTreeMap::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.assessments.len()
    }

    pub fn insert_assessment(&mut self, player: Player, assessment: PlayerAssessment) {
        let prev = self.assessments.insert(player, assessment);
        assert!(prev.is_none(), "Player assessment inserted twice");
    }

    pub fn insert_player(&mut self, player: Player, position: PlayerPosition, grade: PlayerGrade) {
        let assessment = PlayerAssessment {
            position: Some(position),
            grade,
            goals: PlayerGoals::zero(),
            yr_cards: PlayerCards::no(),
            red_cards: PlayerCards::no(),
        };
        self.insert_assessment(player, assessment)
    }

    pub fn insert_goals(&mut self, player: Player, goals: PlayerGoals) {
        let assessment = self
            .assessments
            .entry(player)
            .or_insert(PlayerAssessment::empty());
        assessment.goals = goals;
    }

    pub fn insert_yr_cards(&mut self, player: Player, cards: PlayerCards) {
        let assessment = self
            .assessments
            .entry(player)
            .or_insert(PlayerAssessment::empty());
        assessment.yr_cards = cards;
    }

    pub fn insert_red_cards(&mut self, player: Player, cards: PlayerCards) {
        let assessment = self
            .assessments
            .entry(player)
            .or_insert(PlayerAssessment::empty());
        assessment.red_cards = cards;
    }

    pub fn iter(&self) -> impl Iterator<Item = (&Player, &PlayerAssessment)> {
        self.assessments.iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&Player, &mut PlayerAssessment)> {
        self.assessments.iter_mut()
    }

    pub fn get(&self, player: &Player) -> Option<&PlayerAssessment> {
        self.assessments.get(player)
    }

    pub fn get_mut(&mut self, player: &Player) -> Option<&mut PlayerAssessment> {
        self.assessments.get_mut(player)
    }

    pub fn remove(&mut self, player: &Player) -> Option<PlayerAssessment> {
        self.assessments.remove(player)
    }

    pub fn serialize<W: Write>(&self, writer: W) -> Result<(), Box<dyn std::error::Error>> {
        let writer = csv::Writer::from_writer(writer);
        self._serialize(writer)
    }

    fn _serialize<W: Write>(
        &self,
        mut writer: csv::Writer<W>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        for (player, assessment) in &self.assessments {
            let entry = CsvEntry {
                last_name: player.last_name().to_string(),
                first_name: player.first_name().map(|s| s.to_string()),
                positon: assessment
                    .position
                    .as_ref()
                    .map(|pos| pos.to_str().to_string()),
                points: assessment.grade.points(),
                goals: assessment.goals.goals(),
                yellow_red_cards: assessment.yr_cards.cards(),
                red_cards: assessment.red_cards.cards(),
            };

            writer.serialize(entry)?;
        }

        Ok(())
    }

    pub fn deserialize<R: Read>(
        reader: R,
    ) -> Result<MatchdayAssessment, Box<dyn std::error::Error>> {
        let reader = csv::Reader::from_reader(reader);
        Self::_deserialize(reader)
    }

    fn _deserialize<R: Read>(
        mut reader: csv::Reader<R>,
    ) -> Result<MatchdayAssessment, Box<dyn std::error::Error>> {
        let mut matchday_assessment = MatchdayAssessment::new();

        let entries = reader.deserialize();
        for entry in entries {
            let CsvEntry {
                last_name,
                first_name,
                positon,
                points,
                goals,
                yellow_red_cards,
                red_cards,
            } = entry?;

            let player = if let Some(first_name) = first_name {
                Player::new(last_name, first_name)
            } else {
                Player::new_with_single_name(last_name)
            };
            let assessment = PlayerAssessment {
                position: positon.map(|pos| {
                    PlayerPosition::from_str(pos).expect("Failed to parse csv (position)")
                }),
                grade: PlayerGrade::from_points(points).expect("Failed to parse csv (grade)"),
                goals: PlayerGoals::new(goals),
                yr_cards: PlayerCards::new(yellow_red_cards)
                    .expect("Failed to parse csv (yellow_red_cards)"),
                red_cards: PlayerCards::new(red_cards).expect("Failed to parse csv (red cards)"),
            };

            matchday_assessment.insert_assessment(player, assessment);
        }

        Ok(matchday_assessment)
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct CsvEntry {
    last_name: String,
    first_name: Option<String>,
    positon: Option<String>,
    points: usize,
    goals: usize,
    yellow_red_cards: usize,
    red_cards: usize,
}

#[test]
fn test_grade_conversion() {
    assert_eq!(PlayerGrade::from_grade(1.0).unwrap().points(), 11);
    assert_eq!(PlayerGrade::from_grade(2.5).unwrap().points(), 8);
    assert_eq!(PlayerGrade::from_grade(6.0).unwrap().points(), 1);
    assert_eq!(PlayerGrade::from_points(11).unwrap().grade().unwrap(), 1.0);
    assert_eq!(PlayerGrade::from_points(8).unwrap().grade().unwrap(), 2.5);
    assert_eq!(PlayerGrade::from_points(1).unwrap().grade().unwrap(), 6.0);
    assert!(PlayerGrade::zero().grade().is_none());
}
