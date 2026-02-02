use crate::github_api::utils::get_followers;

mod github_api;

#[tokio::main]
async fn main() {
    let username = String::from("adityakakarla");
    let followers = get_followers(&username).await.unwrap();

    for follower in followers {
        println!("{:?}", follower);
    }
}
