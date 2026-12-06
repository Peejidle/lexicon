use rand::seq::IndexedRandom;
use serde_json::Value;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let text = fs::read_to_string("names.json")?;
    let data: Value = serde_json::from_str(&text)?;

    let entries = data
        .as_array()
        .ok_or("names.json should contain an array")?;

    let mut rng = rand::rng();
    let entry = entries.choose(&mut rng).ok_or("names.json is empty")?;

    let name = entry["name"].as_str().unwrap_or("(no name)");
    let description = entry["description"].as_str().unwrap_or("(no description)");

    println!("{name}: {description}");

    Ok(())
}
