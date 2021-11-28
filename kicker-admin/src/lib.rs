#![allow(unused)]

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use kicker_game::assessment::MatchdayAssessment;
use kicker_game::manager::ManagerTeam;
use kicker_game::{Season, SeasonMatchday, SeasonRound};
use kicker_server_api::*;
use reqwest::{Method, RequestBuilder, Response};
use serde::Serialize;

pub type Index = GetIndexResponse;
pub type Result<T> = reqwest::Result<T>;

pub async fn get_index(
    server: &str,
    username: &str,
    password: &str,
    season: Season,
) -> Result<Index> {
    let response = get(server, &format!("index/{}", season), username, password).await?;
    assert!(response.status().is_success());

    let index: GetIndexResponse = response
        .json()
        .await
        .expect("Failed to deserialize index answer");

    Ok(index)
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
    assert!(response.status().is_success());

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
    assert!(response.status().is_success());

    Ok(())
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
    assert!(response.status().is_success());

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
    assert!(response.status().is_success());

    Ok(())
}

pub async fn add_league(
    server: &str,
    username: &str,
    password: &str,
    league: String,
) -> Result<()> {
    let request = AddLeagueRequest { league };

    let response = post(server, "league", username, password, &request).await?;
    assert!(response.status().is_success());

    Ok(())
}

pub async fn remove_league(
    server: &str,
    username: &str,
    password: &str,
    league: String,
) -> Result<()> {
    let request = RemoveLeagueRequest { league };

    let response = delete(server, "league", username, password, &request).await?;
    assert!(response.status().is_success());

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
    assert!(response.status().is_success());

    Ok(())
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
}

async fn get(server: &str, what: &str, username: &str, password: &str) -> Result<Response> {
    request(server, what, Method::GET, username, password)
        .send()
        .await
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
}
