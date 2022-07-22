use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;

use anyhow::Result;
use kicker_admin::*;
use kicker_admin_cfg::{Config, ServerConfig};
use kicker_database::Database;
use kicker_game::{Season, SeasonMatchday, SeasonRound};
use structopt::StructOpt;

#[derive(StructOpt)]
#[structopt(about = "Admin tool for the kicker manager game website")]
struct Opt {
    /// Server configuration file
    #[structopt(long, default_value = "./kicker-admin-config.toml")]
    config: PathBuf,
    /// Local database path
    #[structopt(long, default_value = "./data")]
    database: PathBuf,
    /// Command to execute
    #[structopt(subcommand)]
    cmd: Cmd,
}

#[derive(StructOpt)]
enum Cmd {
    /// Get information from the server database
    Get(GetCmd),
    /// Add information to the server database
    Add(AddCmd),
    /// Remove information from the server database
    Remove(RemoveCmd),
}

#[derive(StructOpt)]
enum GetCmd {
    /// Get the current server database index
    Index(IndexOpt),
}

#[derive(StructOpt)]
enum AddCmd {
    /// Add a matchday to the server database
    Matchday(MatchdayOpt),
    /// Add a manager team to the server database
    Manager(ManagerOpt),
    /// Add a league to the server database
    League(LeagueOpt),
    /// Add a league authentification to the server database
    Authentification(AuthOpt),
}

#[derive(StructOpt)]
enum RemoveCmd {
    /// Remove a matchday from the server database
    Matchday(MatchdayOpt),
    /// Remove a manager team from the server database
    Manager(ManagerOpt),
    /// Remove a league from the server database
    League(LeagueOpt),
}

#[derive(StructOpt)]
struct IndexOpt {
    /// Season
    #[structopt(default_value)]
    season: Season,
}

#[derive(StructOpt)]
struct MatchdayOpt {
    /// Season matchday
    #[structopt()]
    matchday: SeasonMatchday,
}

#[derive(StructOpt)]
struct ManagerOpt {
    /// League of the manager team
    #[structopt(long)]
    league: String,
    /// Season of the manager team
    #[structopt(long, default_value)]
    season: Season,
    /// Season round of the manager team
    #[structopt(long)]
    round: SeasonRound,
    /// Name of the manager to be removed
    #[structopt()]
    manager: String,
}

#[derive(StructOpt)]
struct LeagueOpt {
    /// Season for the league
    #[structopt(long, default_value)]
    season: Season,
    /// Name of the league
    #[structopt()]
    league: String,
}

#[derive(StructOpt)]
struct AuthOpt {
    /// League name
    #[structopt(long)]
    league: String,
    /// League season
    #[structopt(long, default_value)]
    season: Season,
    /// Authentification username
    #[structopt(long)]
    username: String,
    /// Authentification password
    #[structopt(long)]
    password: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    run().await
}

async fn run() -> Result<()> {
    let args = Opt::from_args_safe()?;

    if !args.config.exists() {
        panic!(
            "Configuration file {} was not found!!",
            args.config.to_string_lossy()
        );
    }

    let mut config_file = std::fs::File::open(args.config)?;
    let mut config = String::new();
    config_file.read_to_string(&mut config)?;

    let config = Config::from_str(&config)?;

    if !args.database.exists() {
        panic!(
            "Database {} was not found!!",
            args.database.to_string_lossy()
        )
    }

    let database = args.database;
    let database = Database::init(&database)?;

    match args.cmd {
        Cmd::Get(cmd) => cmd_get(cmd, &config, database).await,
        Cmd::Add(cmd) => cmd_add(cmd, &config, database).await,
        Cmd::Remove(cmd) => cmd_remove(cmd, &config, database).await,
    }
}

async fn cmd_get(cmd: GetCmd, config: &Config, database: Database) -> Result<()> {
    match cmd {
        GetCmd::Index(opt) => cmd_get_index(opt, config, database).await,
    }
}

async fn cmd_add(cmd: AddCmd, config: &Config, database: Database) -> Result<()> {
    match cmd {
        AddCmd::Matchday(opt) => cmd_add_matchday(opt, config, database).await,
        AddCmd::Manager(opt) => cmd_add_manager(opt, config, database).await,
        AddCmd::League(opt) => cmd_add_league(opt, config, database).await,
        AddCmd::Authentification(opt) => cmd_add_authentification(opt, config, database).await,
    }
}

async fn cmd_remove(cmd: RemoveCmd, config: &Config, database: Database) -> Result<()> {
    match cmd {
        RemoveCmd::Matchday(opt) => cmd_remove_matchday(opt, config, database).await,
        RemoveCmd::Manager(opt) => cmd_remove_manager(opt, config, database).await,
        RemoveCmd::League(opt) => cmd_remove_league(opt, config, database).await,
    }
}

async fn cmd_get_index(opt: IndexOpt, config: &Config, _: Database) -> Result<()> {
    let ServerConfig {
        address,
        port,
        username,
        password,
    } = &config.remote;

    let mut server = address.clone();
    if let Some(port) = port {
        server += ":";
        server += &port.to_string();
    }

    let IndexOpt { season } = opt;

    println!("Getting index from server database for season {}", season);
    let index = get_index(&server, username, password, season)
        .await
        .expect("Failed to get index from server database");

    println!("Successfully got index from server database\n");

    println!("--- Server database index: ---");
    println!("\nMatchdays:");
    for matchday in &index.matchdays {
        println!("- {} (Hash: {})", matchday.matchday, matchday.hash);
    }

    println!("\nClubs:");
    for club in &index.clubs {
        println!("- {} (Hash: {})", club.club, club.hash);
    }

    let mut leagues: BTreeMap<(String, Season, SeasonRound), Vec<(String, String)>> =
        BTreeMap::new();
    for manager in index.manager {
        let manager_list = leagues
            .entry((manager.league, manager.season, manager.round))
            .or_default();
        manager_list.push((manager.manager, manager.hash));
    }

    for league in leagues {
        let ((league, season, round), manager) = league;

        println!("\nLeague {}/{} ({} round):", league, season, round);
        for manager in &manager {
            let (manager, hash) = manager;

            println!("- {} (Hash: {})", manager, hash);
        }
    }

    println!("");
    Ok(())
}

async fn cmd_add_matchday(opt: MatchdayOpt, config: &Config, database: Database) -> Result<()> {
    let ServerConfig {
        address,
        port,
        username,
        password,
    } = &config.remote;

    let mut server = address.clone();
    if let Some(port) = port {
        server += ":";
        server += &port.to_string();
    }

    let MatchdayOpt { matchday } = opt;

    println!("Loading assessment for matchday {} from database", matchday);
    let assessment = database
        .get_matchday(matchday.season, matchday.matchday)
        .expect("Failed to find assessment for matchday in database");

    println!("Adding matchday assessment to server database");
    add_matchday(&server, username, password, matchday, assessment.clone())
        .await
        .expect("Failed to add matchday assessment to server database");

    println!("Successfully added matchday assessment to server database");
    Ok(())
}

async fn cmd_add_manager(opt: ManagerOpt, config: &Config, database: Database) -> Result<()> {
    let ServerConfig {
        address,
        port,
        username,
        password,
    } = &config.remote;

    let mut server = address.clone();
    if let Some(port) = port {
        server += ":";
        server += &port.to_string();
    }

    let ManagerOpt {
        league,
        season,
        round,
        manager,
    } = opt;

    println!(
        "Loading manager team for manager {} ({}/{} - {} round) from local database",
        manager, league, season, round
    );
    let team = database
        .get_manager(season, &league, round, &manager)
        .expect("Failed to find manager team in database");

    println!("Adding manager team to server database");
    add_manager(
        &server,
        username,
        password,
        league,
        season,
        round,
        manager,
        team.clone(),
    )
    .await
    .expect("Failed to add manager team to server database");

    println!("Successfully added manager team to server database",);
    Ok(())
}

async fn cmd_add_league(opt: LeagueOpt, config: &Config, _: Database) -> Result<()> {
    let ServerConfig {
        address,
        port,
        username,
        password,
    } = &config.remote;

    let mut server = address.clone();
    if let Some(port) = port {
        server += ":";
        server += &port.to_string();
    }

    let LeagueOpt { season, league } = opt;

    println!("Adding league {} to server database", league);
    add_league(&server, username, password, league, season)
        .await
        .expect("Failed to add league to server database");

    println!("Successfully added league to server database");
    Ok(())
}

async fn cmd_add_authentification(opt: AuthOpt, config: &Config, _: Database) -> Result<()> {
    let ServerConfig {
        address,
        port,
        username,
        password,
    } = &config.remote;

    let mut server = address.clone();
    if let Some(port) = port {
        server += ":";
        server += &port.to_string();
    }

    let admin_username = username;
    let admin_password = password;

    let AuthOpt {
        league,
        season,
        username,
        password,
    } = opt;

    println!(
        "Adding authentification for league {} to server database",
        league
    );
    set_authentification(
        &server,
        admin_username,
        admin_password,
        league,
        season,
        username,
        password,
    )
    .await
    .expect("Failed to add league authentification to server dabase");

    println!("Successfully added league authentification to server database");
    Ok(())
}

async fn cmd_remove_matchday(opt: MatchdayOpt, config: &Config, _: Database) -> Result<()> {
    let ServerConfig {
        address,
        port,
        username,
        password,
    } = &config.remote;

    let mut server = address.clone();
    if let Some(port) = port {
        server += ":";
        server += &port.to_string();
    }

    let MatchdayOpt { matchday } = opt;

    println!(
        "Removing matchday assessment for matchday {} from server database",
        matchday
    );
    remove_matchday(&server, username, password, matchday)
        .await
        .expect("Failed to remove matchday assessment from server database");

    println!("Successfully removed matchday assessment from server database",);
    Ok(())
}

async fn cmd_remove_manager(opt: ManagerOpt, config: &Config, _: Database) -> Result<()> {
    let ServerConfig {
        address,
        port,
        username,
        password,
    } = &config.remote;

    let mut server = address.clone();
    if let Some(port) = port {
        server += ":";
        server += &port.to_string();
    }

    let ManagerOpt {
        league,
        season,
        round,
        manager,
    } = opt;

    println!(
        "Removing manager team of manager {} ({}/{} - {} round) from server database",
        manager, league, season, round
    );
    remove_manager(&server, username, password, league, season, round, manager)
        .await
        .expect("Failed to remove manager team from server database");

    println!("Successfully removed manager team from server database");
    Ok(())
}

async fn cmd_remove_league(opt: LeagueOpt, config: &Config, _: Database) -> Result<()> {
    let ServerConfig {
        address,
        port,
        username,
        password,
    } = &config.remote;

    let mut server = address.clone();
    if let Some(port) = port {
        server += ":";
        server += &port.to_string();
    }

    let LeagueOpt { season, league } = opt;

    println!("Removing league {} from server database", league);
    remove_league(&server, username, password, league, season)
        .await
        .expect("Failed to remove league from server database");

    println!("Successfully removed league from server database");
    Ok(())
}
