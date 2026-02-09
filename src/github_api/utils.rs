use std::collections::{HashSet, VecDeque};

use reqwest::get;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Follower {
    login: String,
}

pub async fn get_followers(username: &String) -> Result<Vec<Follower>, reqwest::Error> {
    let url = format!("https://api.github.com/users/{}/followers", username);

    let client = reqwest::Client::new();

    let response = client
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header("User-Agent", "github-connections-agent")
        .send()
        .await?;

    let followers: Vec<Follower> = response.json().await?;

    Ok(followers)
}

pub async fn get_nth_degree_followers(
    username: &String,
    n: usize,
) -> Result<Vec<Follower>, reqwest::Error> {
    let mut followers = VecDeque::new();
    followers.push_back(Follower {
        login: username.clone(),
    });

    let mut visited = HashSet::new();
    visited.insert(username.clone());

    for _ in 0..n {
        let queue_length = followers.len();
        for _ in 0..queue_length {
            let username = followers.pop_front().unwrap();
            let curr_followers = get_followers(&username.login).await?;
            curr_followers.into_iter().for_each(|follower| {
                if !visited.contains(&follower.login) {
                    visited.insert(follower.login.clone());
                    followers.push_back(follower);
                }
            });
        }
    }

    Ok(followers.into_iter().collect())
}
