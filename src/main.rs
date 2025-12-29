use std::fs::File;
use serde::Deserialize;
use std::process::Command;
use std::io::{copy, Write};
use image::ImageReader;
#[derive(Deserialize,Debug)]
struct Animal {
    image: String,
    id: i32,
    scientific_name: String,
    conservation_status: String,
    group: String,
    iso_code: String,
    common_name: String
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();

    let resp = client.get("https://aes.shenlu.me/api/v1/random")
        .send().await?.json::<Animal>().await?;
    let mut file = File::create("image.png")?;
    let mut image_get = client.get(&resp.image).send().await?.bytes().await?;
    // println!("{:#?}", resp);
    file.write_all(&mut image_get)?;

    let output = Command::new("convert")
        .arg("image.png")
        .arg("-geometry")
        .arg("800x480")
        .arg("sixel:-")
        .output()
        .expect("Failed to execute command");

    std::io::stdout().write_all(&output.stdout)?;
    std::io::stdout().flush()?;

    // let resp_cat = client
    //         .get("https://api.thecatapi.com/v1/images/search?size=med&mime_types=jpg&format=json&has_breeds=true&order=RANDOM&page=0&limit=15&api_key=live_NVVnNN4KwffuS5bXcbKeCFFhhFqMDyx5OpOKtfiru1cA5oDV31U2jfRMSByx36xO")
    //         .send().await?;
    //     println!("{:#?}", resp_cat);

    Ok(())
}
