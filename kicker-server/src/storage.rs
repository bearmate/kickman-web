use std::collections::BTreeMap;
use std::fs::File;
use std::path::{Path, PathBuf};

use kicker::club::{Club, ClubName};
use kicker::manager::{Season, Team, Year};
use kicker::{MatchdayAssessment, Player};

#[derive(Debug)]
pub struct Data {
    pub data: BTreeMap<Year, YearData>,
}

impl Data {
    pub fn load() -> Result<Data, Box<dyn std::error::Error>> {
        let year = Year::from_str("2021-22").unwrap();
        let year_data = YearData::load(&year)?;
        let mut data = BTreeMap::new();
        data.insert(year, year_data);
        Ok(Data { data })
    }
}

#[derive(Debug)]
pub struct YearData {
    pub managers: BTreeMap<String, ManagerData>,
    pub matches: BTreeMap<usize, MatchData>,
}

impl YearData {
    fn load(year: &Year) -> Result<YearData, Box<dyn std::error::Error>> {
        let managers = Self::load_managers(year)?;
        let matches = Self::load_matches(year)?;
        Ok(YearData { managers, matches })
    }

    fn load_managers(
        year: &Year,
    ) -> Result<BTreeMap<String, ManagerData>, Box<dyn std::error::Error>> {
        let mut map: BTreeMap<String, ManagerData> = BTreeMap::new();

        let manager_files = load_manager_files()?;
        if let Some(manager_files) = manager_files.get(year) {
            for (manager, files) in manager_files {
                assert!(map
                    .insert(manager.to_string(), ManagerData::load(files)?)
                    .is_none());
            }
        }

        Ok(map)
    }

    fn load_matches(year: &Year) -> Result<BTreeMap<usize, MatchData>, Box<dyn std::error::Error>> {
        let mut map: BTreeMap<usize, MatchData> = BTreeMap::new();

        let match_files = load_match_files()?;
        if let Some(match_files) = match_files.get(year) {
            for (matchday, file) in match_files {
                assert!(map.insert(*matchday, MatchData::load(file)?).is_none());
            }
        }

        Ok(map)
    }
}

#[derive(Debug)]
pub struct ManagerData {
    pub winter_team: Team,
    pub summer_team: Option<Team>,
}

impl ManagerData {
    fn load(files: &BTreeMap<Season, PathBuf>) -> Result<ManagerData, Box<dyn std::error::Error>> {
        let winter_team_file = files.get(&Season::Winter).expect("Missing manager file");
        let winter_team_file = File::open(winter_team_file)?;

        let winter_team = Team::deserialize(winter_team_file)?;

        let mut summer_team = None;

        if let Some(summer_team_file) = files.get(&Season::Summer) {
            let summer_team_file = File::open(summer_team_file)?;

            summer_team = Some(Team::deserialize(summer_team_file)?);
        }

        Ok(ManagerData {
            winter_team,
            summer_team,
        })
    }
}

#[derive(Debug)]
pub struct MatchData {
    pub assessment: MatchdayAssessment,
}

impl MatchData {
    fn load(file: &Path) -> Result<MatchData, Box<dyn std::error::Error>> {
        let file = std::fs::File::open(file)?;
        let assessment = MatchdayAssessment::deserialize(file)?;
        Ok(MatchData { assessment })
    }
}

fn load_manager_files(
) -> Result<BTreeMap<Year, BTreeMap<String, BTreeMap<Season, PathBuf>>>, Box<dyn std::error::Error>>
{
    let mut map: BTreeMap<Year, BTreeMap<String, BTreeMap<Season, PathBuf>>> = BTreeMap::new();

    for file in std::fs::read_dir("./data/manager/")? {
        let file = file?;
        let stem = file
            .path()
            .file_stem()
            .expect("Invalid file in manager folder")
            .to_string_lossy()
            .to_string();

        let mut stem_parts = stem.split("_");
        let name = stem_parts.next().expect("Invalid manager filename");
        let year = stem_parts
            .next()
            .map(|s| Year::from_str(s))
            .flatten()
            .expect("Invalid manager filename");
        let season = stem_parts
            .next()
            .map(|s| Season::from_str(s))
            .flatten()
            .expect("Invalid manager filename");
        assert!(stem_parts.next().is_none(), "Invalid mamager filename");

        let map = map.entry(year).or_insert_with(|| BTreeMap::new());
        let map = map
            .entry(name.to_string())
            .or_insert_with(|| BTreeMap::new());
        assert!(map.insert(season, file.path()).is_none());
    }

    Ok(map)
}

fn load_match_files() -> Result<BTreeMap<Year, BTreeMap<usize, PathBuf>>, Box<dyn std::error::Error>>
{
    let mut map: BTreeMap<Year, BTreeMap<usize, PathBuf>> = BTreeMap::new();

    for file in std::fs::read_dir("./data/matches/")? {
        let file = file?;
        let stem = file
            .path()
            .file_stem()
            .expect("Invalid file in matches folder")
            .to_string_lossy()
            .to_string();

        let mut stem_parts = stem.split("_");
        let year = stem_parts
            .next()
            .map(|s| Year::from_str(s))
            .flatten()
            .expect("Invalid match filename");
        let matchday: usize = stem_parts
            .next()
            .map(|s| s.parse().ok())
            .flatten()
            .expect("Invalid manager filename");
        assert!(stem_parts.next().is_none(), "Invalid mamager filename");

        let map = map.entry(year).or_insert_with(|| BTreeMap::new());
        assert!(map.insert(matchday, file.path()).is_none());
    }

    Ok(map)
}

#[derive(Debug)]
pub struct PlayerIndex {
    player: BTreeMap<Player, ClubName>,
}

impl PlayerIndex {
    pub fn get(&self, player: &Player) -> Option<&ClubName> {
        self.player.get(player)
    }

    pub fn load() -> Result<PlayerIndex, Box<dyn std::error::Error>> {
        let mut player = BTreeMap::new();

        for file in std::fs::read_dir("./data/clubs/")? {
            let file = file?;
            let file = file.path();
            let stem = file
                .file_stem()
                .expect("Invalid file in clubs folder")
                .to_string_lossy()
                .to_string();

            let file = File::open(file)?;

            let club_name = ClubName::new(stem);
            let club = Club::deserialize(file)?;

            for p in club.player() {
                if player.insert(p.clone(), club_name.clone()).is_some() {
                    eprintln!("WARNING: Player {} was found multiple times!!", p.name());
                }
            }
        }

        Ok(PlayerIndex { player })
    }
}
