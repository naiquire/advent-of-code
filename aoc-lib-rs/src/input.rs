use reqwest::blocking::Client;
use std::env;
use std::error::Error;

pub fn download(year: u32, day: u32) -> Result<String, Box<dyn Error>> {
    dotenvy::dotenv().ok();
    let session = env::var("AOC_SESSION")?;
    let client = Client::new();

    let uri = format!("https://adventofcode.com/{}/day/{}/input", year, day);
    let cookie = format!("session={}", session);
    Ok(client.get(uri)
        .header("Cookie", cookie)
        .send()?
        .error_for_status()?
        .text()?)
}
