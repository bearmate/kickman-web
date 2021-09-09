//! # Core kicker types
//!
//! This crate provides the basic types and building blocks for working with
//! football players and their clubs etc.
//!
//! ## Features
//!
//! The ``serde`` feature can be enabled to implement serialization and
//! deserialization for some types.

use std::fmt::{self, Debug};
use std::num::{NonZeroU8, NonZeroUsize};
use std::str::FromStr;

use chrono::Datelike;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Football player
///
/// Collection of Attributes to identify a football player.
/// Currently this includes only the last name and an optional first name.
///
/// Additional attributes may be needed for identification in the future, when
/// multiple players with the exactly same names need to be distinguished from
/// each other.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub struct Player {
    last_name: String,
    first_name: Option<String>,
}

impl Player {
    /// Creates a new player with a name and an optional first name
    pub fn new(last_name: String, first_name: Option<String>) -> Player {
        Player {
            last_name,
            first_name,
        }
    }

    /// Returns the last name of the player
    pub fn last_name(&self) -> &str {
        self.last_name.as_str()
    }

    /// Returns the first name of the player or ``None`` if the player has none
    pub fn first_name(&self) -> Option<&str> {
        self.first_name.as_ref().map(|s| s.as_str())
    }

    /// Returns the complete player name with leading last name
    ///
    /// The exact form of the name is "<last_name>[, <first_name>]".
    pub fn name(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for Player {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.last_name)?;
        if let Some(ref first_name) = self.first_name {
            write!(f, ", {}", first_name)?;
        }
        Ok(())
    }
}

/// Grade for a player or a club
///
/// The grade is a number between ``1.0`` and ``6.0`` in ``0.5`` steps where
/// ``1.0`` is the best and ``6.0`` the worst possible grade.
///
/// A grade can also be described in the form of points. Every point describes
/// an improvement of the grade by a ``0.5`` step. The exact conversion is
/// described by the following table:
///
/// | Grade | Points |
/// |:-----:|-------:|
/// |  1.0  |     11 |
/// |  1.5  |     10 |
/// |  2.0  |      9 |
/// |  2.5  |      8 |
/// |  3.0  |      7 |
/// |  3.5  |      6 |
/// |  4.0  |      5 |
/// |  4.5  |      4 |
/// |  5.0  |      3 |
/// |  5.5  |      2 |
/// |  6.0  |      1 |
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub struct Grade {
    points: u8,
}

impl Grade {
    /// Creates a grade from a number of points
    ///
    /// The points need to be in the range of 1 to 11.
    /// For the exact conversion rules see the documentation of ``Grade``.
    ///
    /// If the provided points are not in the valid range the function returns
    /// ``None``.
    pub fn from_points(points: u8) -> Option<Grade> {
        if points < 1 || points > 11 {
            None
        } else {
            Some(Grade { points })
        }
    }

    /// Creates a grade from a decimal
    ///
    /// The provided decimal needs to be a multiple of ``0.5`` between ``1.0``
    /// and ``6.0``.
    ///
    /// If the provided decimal does not describe a valid grade the function
    /// returns ``None``.
    pub fn from_decimal(decimal: f32) -> Option<Grade> {
        if !decimal.is_normal() {
            return None;
        }
        let points = 13.0 - decimal / 0.5;
        if (1.0 - points.fract()) > f32::EPSILON && points.fract() > f32::EPSILON {
            return None;
        }
        let points = points.round();
        if points < 1.0 || points > 11.0 {
            return None;
        }
        let points = points as u8;
        Self::from_points(points)
    }

    /// Returns the number of points described by the grade
    ///
    /// For the exact conversion rules see the documentation of ``Grade``.
    pub fn as_points(&self) -> u8 {
        self.points
    }

    /// Returns the grade as a decimal
    pub fn as_decimal(&self) -> f32 {
        (13 - self.points) as f32 * 0.5
    }
}

impl fmt::Display for Grade {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.1}", self.as_decimal())
    }
}

impl FromStr for Grade {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse()
            .ok()
            .map(|dec| Self::from_decimal(dec))
            .flatten()
            .ok_or_else(|| ParseError::new(s, "season"))
    }
}

/// Player position
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum Position {
    Goalkeeper,
    Defender,
    Midfielder,
    Forward,
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Position::Goalkeeper => write!(f, "Goalkeeper"),
            Position::Defender => write!(f, "Defender"),
            Position::Midfielder => write!(f, "Midfielder"),
            Position::Forward => write!(f, "Forward"),
        }
    }
}

impl FromStr for Position {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Goalkeeper" => Ok(Position::Goalkeeper),
            "Defender" => Ok(Position::Defender),
            "Midfielder" => Ok(Position::Midfielder),
            "Forward" => Ok(Position::Forward),
            _ => Err(ParseError::new(s, "season")),
        }
    }
}

/// Football season
#[derive(Debug)]
pub struct Season {
    year: NonZeroUsize,
}

impl Season {
    /// Creates a new ``Season`` object given the starting year of it
    ///
    /// Returns ``None`` if the provided year is 0.
    pub fn new(year: usize) -> Option<Season> {
        let year = NonZeroUsize::new(year)?;
        Some(Season { year })
    }

    /// Returns the two years where the season takes place
    pub fn year(&self) -> (usize, usize) {
        let year = self.year.into();
        (year, year + 1)
    }

    /// Returns the season of the current day
    ///
    /// The breaking point between the seasons is the between june and july.
    pub fn current() -> Season {
        let dt = chrono::Local::now();
        let year = dt.year() as usize;
        let year = match SeasonRound::from_date_time(dt) {
            SeasonRound::First => year,
            SeasonRound::Second => year - 1,
        };
        Season::new(year).unwrap()
    }
}

impl fmt::Display for Season {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let years = self.year();
        write!(f, "{}-{:2}", years.0, years.1 % 100)
    }
}

impl FromStr for Season {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut iter = s.split("-");
        let year0 = match iter.next() {
            Some(year) => year,
            None => return Err(ParseError::new(s, "season")),
        };
        let year0: usize = match year0.parse() {
            Ok(year) => year,
            Err(_) => return Err(ParseError::new(s, "season")),
        };
        if let Some(year1) = iter.next() {
            if !year1
                .parse()
                .map(|year: usize| year < year0 && (year0 - year) % 100 == 1)
                .unwrap_or(true)
            {
                return Err(ParseError::new(s, "season"));
            }
            if iter.next().is_some() {
                return Err(ParseError::new(s, "season"));
            }
        }
        if let Some(season) = Season::new(year0) {
            Ok(season)
        } else {
            Err(ParseError::new(s, "season"))
        }
    }
}

/// Season round
#[derive(Debug)]
pub enum SeasonRound {
    First,
    Second,
}

impl SeasonRound {
    /// Returns the season round for the current day
    pub fn current() -> SeasonRound {
        let dt = chrono::Local::now();
        Self::from_date_time(dt)
    }

    /// Returns the season round for a specific day
    fn from_date_time(dt: impl chrono::Datelike) -> SeasonRound {
        match dt.month() {
            1..=6 => SeasonRound::Second,
            7..=12 => SeasonRound::First,
            _ => unreachable!(),
        }
    }
}

impl fmt::Display for SeasonRound {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SeasonRound::First => write!(f, "first"),
            SeasonRound::Second => write!(f, "second"),
        }
    }
}

impl FromStr for SeasonRound {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "first" => Ok(SeasonRound::First),
            "second" => Ok(SeasonRound::Second),
            _ => Err(ParseError::new(s, "season round")),
        }
    }
}

/// Season matchday
#[derive(Debug)]
pub struct Matchday(NonZeroU8);

impl Matchday {
    /// Crates a new matchday object with the given day
    ///
    /// The day needs to be between 1 and 34, otherwise the function returns
    /// ``None``.
    pub fn new(day: u8) -> Option<Matchday> {
        if day > 34 {
            None
        } else {
            NonZeroU8::new(day).map(|day| Matchday(day))
        }
    }
}

impl fmt::Display for Matchday {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for Matchday {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let day: u8 = match s.parse() {
            Ok(day) => day,
            Err(_) => return Err(ParseError::new(s, "matchday")),
        };
        Self::new(day).ok_or_else(|| ParseError::new(s, "matchday"))
    }
}

/// Football club squad
///
/// Collection of all players of a club.
pub struct Squad {
    goalkeeper: Vec<Player>,
    defender: Vec<Player>,
    midfielder: Vec<Player>,
    forward: Vec<Player>,
}

impl Squad {
    /// Creates a new squad given a set of players
    pub fn new(
        goalkeeper: Vec<Player>,
        defender: Vec<Player>,
        midfielder: Vec<Player>,
        forward: Vec<Player>,
    ) -> Squad {
        Squad {
            goalkeeper,
            defender,
            midfielder,
            forward,
        }
    }

    /// Returns an iterator over all goalkeeper in the squad
    pub fn goalkeeper(&self) -> impl Iterator<Item = &Player> {
        self.goalkeeper.iter()
    }

    /// Returns an iterator over all defenders in the squad
    pub fn defender(&self) -> impl Iterator<Item = &Player> {
        self.defender.iter()
    }

    /// Returns an iterator over all midfielder in the sqaud
    pub fn midfielder(&self) -> impl Iterator<Item = &Player> {
        self.midfielder.iter()
    }

    /// Returns an iterator over all forward player in the squad
    pub fn forward(&self) -> impl Iterator<Item = &Player> {
        self.forward.iter()
    }

    /// Returns an iterator over all players in the squad
    pub fn player(&self) -> impl Iterator<Item = (&Player, Position)> {
        self.goalkeeper()
            .map(|p| (p, Position::Goalkeeper))
            .chain(self.defender().map(|p| (p, Position::Defender)))
            .chain(self.midfielder().map(|p| (p, Position::Midfielder)))
            .chain(self.forward().map(|p| (p, Position::Forward)))
    }

    /// Checks whether a player is contained in the squad
    pub fn contains(&self, player: &Player) -> bool {
        self.goalkeeper.contains(player)
            || self.defender.contains(player)
            || self.midfielder.contains(player)
            || self.forward.contains(player)
    }
}

/// An error while parsing text
#[derive(Debug)]
pub struct ParseError {
    /// The text that could not be parsed
    pub text: String,
    type_name: &'static str,
}

impl ParseError {
    fn new<S: ToString>(text: S, type_name: &'static str) -> ParseError {
        ParseError {
            text: text.to_string(),
            type_name,
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Failed to parse \"{}\" as {}", self.text, self.type_name)
    }
}

impl std::error::Error for ParseError {}
