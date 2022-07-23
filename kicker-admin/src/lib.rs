#![allow(unused)]

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::str::SplitTerminator;
use std::time::Duration;

use kicker_game::assessment::MatchdayAssessment;
use kicker_game::manager::ManagerTeam;
use kicker_game::{Season, SeasonMatchday, SeasonRound, Squad};
use kicker_server_api::*;
use reqwest::{Method, RequestBuilder, Response};
use serde::Serialize;
use thiserror::Error;

pub type Index = GetIndexResponse;
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Network request failed: {0}")]
    NetworkRequest(#[from] reqwest::Error),
    #[error("Response with unsuccessfull status")]
    ResponseStatus(reqwest::StatusCode),
}

pub async fn get_index(
    server: &str,
    username: &str,
    password: &str,
    season: Season,
) -> Result<Index> {
    let response = get(server, &format!("index/{}", season), username, password).await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::ResponseStatus(status));
    }

    let index: GetIndexResponse = response.json().await?;

    Ok(index)
}

pub async fn get_matchday(
    server: &str,
    username: &str,
    password: &str,
    matchday: SeasonMatchday,
) -> Result<GetMatchdayResponse> {
    let response = get(
        server,
        &format!("matchday/{}/{}", matchday.season, matchday.matchday),
        username,
        password,
    )
    .await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::ResponseStatus(status));
    }

    let assessment: GetMatchdayResponse = response.json().await?;

    Ok(assessment)
}

pub async fn add_matchday(
    server: &str,
    username: &str,
    password: &str,
    matchday: SeasonMatchday,
    assessment: MatchdayAssessment,
) -> Result<()> {
    let request = AddMatchdayRequest {
        matchday,
        assessment,
    };

    let response = post(server, "matchday", username, password, &request).await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::ResponseStatus(status));
    }

    Ok(())
}

pub async fn remove_matchday(
    server: &str,
    username: &str,
    password: &str,
    matchday: SeasonMatchday,
) -> Result<()> {
    let request = RemoveMatchdayRequest { matchday };

    let response = delete(server, "matchday", username, password, &request).await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::ResponseStatus(status));
    }

    Ok(())
}

pub async fn get_manager(
    server: &str,
    username: &str,
    password: &str,
    season: Season,
    league: &str,
    round: SeasonRound,
    manager: &str,
) -> Result<GetManagerResponse> {
    let response = get(
        server,
        &format!("manager/{}/{}/{}/{}", season, league, round, manager),
        username,
        password,
    )
    .await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::ResponseStatus(status));
    }

    let assessment: GetManagerResponse = response.json().await?;

    Ok(assessment)
}

pub async fn add_manager(
    server: &str,
    username: &str,
    password: &str,
    league: String,
    season: Season,
    round: SeasonRound,
    manager: String,
    team: ManagerTeam,
) -> Result<()> {
    let request = AddManagerRequest {
        league,
        season,
        round,
        manager,
        team,
    };

    let response = post(server, "manager", username, password, &request).await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::ResponseStatus(status));
    }

    Ok(())
}

pub async fn remove_manager(
    server: &str,
    username: &str,
    password: &str,
    league: String,
    season: Season,
    round: SeasonRound,
    manager: String,
) -> Result<()> {
    let request = RemoveManagerRequest {
        league,
        season,
        round,
        manager,
    };

    let response = delete(server, "manager", username, password, &request).await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::ResponseStatus(status));
    }

    Ok(())
}

pub async fn get_club(
    server: &str,
    username: &str,
    password: &str,
    season: Season,
    round: SeasonRound,
    club: &str,
) -> Result<GetClubResponse> {
    let club = club.replace(" ", "_").replace(".", "-");

    let response = get(
        server,
        &format!("club/{}/{}/{}", season, round, club),
        username,
        password,
    )
    .await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::ResponseStatus(status));
    }

    let squad: GetClubResponse = response.json().await?;

    Ok(squad)
}

pub async fn add_club(
    server: &str,
    username: &str,
    password: &str,
    season: Season,
    round: SeasonRound,
    club: String,
    squad: Squad,
) -> Result<()> {
    let request = AddClubRequest {
        season,
        round,
        club,
        squad,
    };

    let response = post(server, "club", username, password, &request).await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::ResponseStatus(status));
    }

    Ok(())
}

pub async fn remove_club(
    server: &str,
    username: &str,
    password: &str,
    season: Season,
    round: SeasonRound,
    club: String,
) -> Result<()> {
    let request = RemoveClubRequest {
        season,
        round,
        club,
    };

    let response = delete(server, "club", username, password, &request).await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::ResponseStatus(status));
    }

    Ok(())
}

pub async fn add_league(
    server: &str,
    username: &str,
    password: &str,
    league: String,
    season: Season,
) -> Result<()> {
    let request = AddLeagueRequest { season, league };

    let response = post(server, "league", username, password, &request).await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::ResponseStatus(status));
    }

    Ok(())
}

pub async fn remove_league(
    server: &str,
    username: &str,
    password: &str,
    league: String,
    season: Season,
) -> Result<()> {
    let request = RemoveLeagueRequest { season, league };

    let response = delete(server, "league", username, password, &request).await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::ResponseStatus(status));
    }

    Ok(())
}

pub async fn set_authentification(
    server: &str,
    admin_username: &str,
    admin_password: &str,
    league: String,
    season: Season,
    username: String,
    password: String,
) -> Result<()> {
    let request = AddAuthentificationRequest {
        league,
        season,
        username,
        password,
    };

    let response = post(server, "auth", admin_username, admin_password, &request).await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::ResponseStatus(status));
    }

    Ok(())
}

pub async fn shutdown(server: &str, username: &str, password: &str) -> Result<()> {
    request(server, "shutdown", Method::POST, username, password)
        .send()
        .await
        .map(|_| ())
        .map_err(|err| err.into())
}

fn request(
    server: &str,
    what: &str,
    method: Method,
    username: &str,
    password: &str,
) -> RequestBuilder {
    reqwest::Client::new()
        .request(method, format!("{}/api/{}", server, what))
        .basic_auth(username, Some(password))
        .timeout(Duration::from_secs(3))
}

async fn get(server: &str, what: &str, username: &str, password: &str) -> Result<Response> {
    request(server, what, Method::GET, username, password)
        .send()
        .await
        .map_err(|err| err.into())
}

async fn post<T: Serialize + ?Sized>(
    server: &str,
    what: &str,
    username: &str,
    password: &str,
    body: &T,
) -> Result<Response> {
    request(server, what, Method::POST, username, password)
        .json(body)
        .send()
        .await
        .map_err(|err| err.into())
}

async fn delete<T: Serialize + ?Sized>(
    server: &str,
    what: &str,
    username: &str,
    password: &str,
    body: &T,
) -> Result<Response> {
    request(server, what, Method::DELETE, username, password)
        .json(body)
        .send()
        .await
        .map_err(|err| err.into())
}
