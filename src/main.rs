use crate::github_api::utils::{get_followers, get_nth_degree_followers};

mod github_api;

#[tokio::main]
async fn main() {
    let username = String::from("adityakakarla");

    println!("1st degree followers");

    let followers = get_followers(&username).await.unwrap();
    for follower in followers {
        println!("{:?}", follower);
    }

    println!("2nd degree followers");

    let second_degree_followers = get_nth_degree_followers(&username, 2).await.unwrap();
    for follower in second_degree_followers {
        println!("{:?}", follower);
    }
}
