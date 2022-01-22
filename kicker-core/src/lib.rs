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
use std::hash::{Hash, Hasher};
use std::num::{NonZeroU32, NonZeroU8, ParseFloatError, ParseIntError};
use std::str::FromStr;

use chrono::Datelike;
#[cfg(feature = "serde1")]
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Football player
///
/// Collection of Attributes to identify a football player.
/// Currently this includes only the last name and an optional first name.
///
/// Additional attributes may be needed for identification in the future, when
/// multiple players with the exactly same names need to be distinguished from
/// each other.
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub struct Player {
    last_name: String,
    first_name: Option<String>,
}

impl Hash for Player {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name().hash(state)
    }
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

impl FromStr for Player {
    type Err = ParsePlayerError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split(',');

        let last_name = parts
            .next()
            .ok_or(ParsePlayerError::MissingName)?
            .trim()
            .to_string();
        let first_name = parts.next().map(|s| s.trim().to_string());

        if parts.next().is_some() {
            Err(ParsePlayerError::TooManyParts(s.to_string()))
        } else {
            Ok(Player {
                last_name,
                first_name,
            })
        }
    }
}

/// Error while parsing a player name
#[derive(Error, Debug, Clone)]
pub enum ParsePlayerError {
    #[error("Empty name")]
    MissingName,
    #[error("Name with more than two parts")]
    TooManyParts(String),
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
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct Grade {
    points: u8,
}

impl Hash for Grade {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.points.hash(state)
    }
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
    type Err = ParseGradeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.replace(",", ".");
        let decimal = s.parse()?;
        Grade::from_decimal(decimal).ok_or(ParseGradeError::InvalidGrade(decimal))
    }
}

/// Error while parsing a grade
#[derive(Error, Debug, Clone)]
pub enum ParseGradeError {
    #[error("Invalid floating point number")]
    InvalidNumber(#[from] ParseFloatError),
    #[error("Invalid grade")]
    InvalidGrade(f32),
}

/// Player position
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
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
    type Err = ParsePositionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Goalkeeper" => Ok(Position::Goalkeeper),
            "Defender" => Ok(Position::Defender),
            "Midfielder" => Ok(Position::Midfielder),
            "Forward" => Ok(Position::Forward),
            _ => Err(ParsePositionError::Invalid(s.to_string())),
        }
    }
}

/// Error while parsing a player position
#[derive(Error, Debug, Clone)]
pub enum ParsePositionError {
    #[error("Invalid player position name")]
    Invalid(String),
}

/// Football season
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Season {
    year: NonZeroU32,
}

impl Season {
    /// Creates a new ``Season`` object given the starting year of it
    ///
    /// Returns ``None`` if the provided year is 0.
    pub fn new(year: u32) -> Option<Season> {
        let year = NonZeroU32::new(year)?;
        Some(Season { year })
    }

    /// Returns the two years where the season takes place
    pub fn year(&self) -> (u32, u32) {
        let year = self.year.into();
        (year, year + 1)
    }

    /// Returns the season of the current day
    ///
    /// The breaking point between the seasons is the between june and july.
    pub fn current() -> Season {
        let dt = chrono::Local::now();
        let year = dt.year() as u32;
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

impl Default for Season {
    fn default() -> Self {
        Self::current()
    }
}

impl FromStr for Season {
    type Err = ParseSeasonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut iter = s.split("-");
        let year0 = iter.next().ok_or(ParseSeasonError::MissingYear)?.parse()?;
        if let Some(year1) = iter.next().map(|year| year.parse()).transpose()? {
            if year1 < (year0 % 100) || year1 - (year0 % 100) != 1 {
                return Err(ParseSeasonError::InconsistentYears(year0, year1));
            }
            if iter.next().is_some() {
                return Err(ParseSeasonError::InvalidFormat(s.to_string()));
            }
        }

        Season::new(year0).ok_or(ParseSeasonError::YearZero)
    }
}

/// Error while parsing a football season
#[derive(Error, Debug, Clone)]
pub enum ParseSeasonError {
    #[error("Missing season year")]
    MissingYear,
    #[error("Invalid year number")]
    InvalidYear(#[from] ParseIntError),
    #[error("Year numbers of season are inconsistent")]
    InconsistentYears(u32, u32),
    #[error("Invalid season year format")]
    InvalidFormat(String),
    #[error("Invalid season year zero")]
    YearZero,
}

/// Season round
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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
    type Err = ParseSeasonRoundError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "first" => Ok(SeasonRound::First),
            "second" => Ok(SeasonRound::Second),
            _ => Err(ParseSeasonRoundError::Invalid(s.to_string())),
        }
    }
}

/// Error while parsing a season round
#[derive(Error, Debug, Clone)]
pub enum ParseSeasonRoundError {
    #[error("Invalid season round name")]
    Invalid(String),
}

/// Matchday of a season
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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

    /// Returns the season round of the matchday
    pub fn season_round(&self) -> SeasonRound {
        match self.0.into() {
            1..=17 => SeasonRound::First,
            18..=34 => SeasonRound::Second,
            _ => unreachable!(),
        }
    }
}

impl fmt::Display for Matchday {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for Matchday {
    type Err = ParseMatchdayError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let day = s.parse()?;
        Matchday::new(day).ok_or(ParseMatchdayError::OutOfRange(day))
    }
}

impl Into<u8> for Matchday {
    fn into(self) -> u8 {
        self.0.into()
    }
}

/// Error while parsing a matchday
#[derive(Error, Debug)]
pub enum ParseMatchdayError {
    #[error("Invalid matchday number")]
    InvalidNumber(#[from] ParseIntError),
    #[error("Matchday out of valid range")]
    OutOfRange(u8),
}

/// Combination of a season and a matchday
///
/// A ``SeasonMatchday`` uniquely identifies a matchday.
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SeasonMatchday {
    pub season: Season,
    pub matchday: Matchday,
}

impl fmt::Display for SeasonMatchday {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}/{}", self.season, self.matchday)
    }
}

impl FromStr for SeasonMatchday {
    type Err = ParseSeasonMatchdayError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split('/');
        let parts = (parts.next(), parts.next(), parts.next());

        if let (Some(matchday), None, None) = parts {
            let season = Season::current();
            let matchday = matchday.parse()?;
            Ok(SeasonMatchday { season, matchday })
        } else if let (Some(season), Some(matchday), None) = parts {
            let season = season.parse()?;
            let matchday = matchday.parse()?;
            Ok(SeasonMatchday { season, matchday })
        } else {
            Err(ParseSeasonMatchdayError::InvalidFormat(s.to_string()))
        }
    }
}

/// Error while parsing a season matchday
#[derive(Error, Debug)]
pub enum ParseSeasonMatchdayError {
    #[error("Invalid format")]
    InvalidFormat(String),
    #[error("Error while parsing season")]
    InvalidSeason(#[from] ParseSeasonError),
    #[error("Error while parsing matchday")]
    InvalidMatchday(#[from] ParseMatchdayError),
}

/// Football club squad
///
/// Collection of all players of a club.
#[cfg_attr(feature = "serde1", derive(Serialize, Deserialize))]
#[derive(Debug, Clone)]
pub struct Squad {
    goalkeeper: Vec<Player>,
    defender: Vec<Player>,
    midfielder: Vec<Player>,
    forward: Vec<Player>,
}

impl Hash for Squad {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for goalkeeper in &self.goalkeeper {
            goalkeeper.hash(state);
        }
        for defender in &self.defender {
            defender.hash(state);
        }
        for midfielder in &self.midfielder {
            midfielder.hash(state);
        }
        for forward in &self.forward {
            forward.hash(state);
        }
    }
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

    /// Returns the number of players in the squad
    pub fn len(&self) -> usize {
        self.goalkeeper.len() + self.defender.len() + self.midfielder.len() + self.forward.len()
    }
}
