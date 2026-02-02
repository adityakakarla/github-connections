use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Follower {
    pub login: String,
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
