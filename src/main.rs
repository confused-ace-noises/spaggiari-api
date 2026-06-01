use std::{fs, io};

use spaggiari_api::{ApiClient, Credentials};

#[tokio::main]
async fn main() {
    println!("Input id:");

    let mut id = String::new();
    io::stdin().read_line(&mut id).expect("failed to capture from stdin");

    println!("Input password");
    let mut password = String::new();
    io::stdin().read_line(&mut password).expect("failed to capture from stdin");

    let client = ApiClient::new(Credentials::new(id.trim(), password.trim())).await;
    
    let json = client.grades_verbatim().await.unwrap();

    let readable = serde_json::to_string_pretty(&json).unwrap();

    fs::write("grades.json", readable).unwrap()

    // let mut num = 0;

    // let grade_numbers = grades.grades.into_iter().map(|grade| {
    //     num += 1;

    //     grade.decimal_value
    // }).collect::<Vec<_>>();

    // println!("{grade_numbers:?}");

    // let mean = grade_numbers.iter().sum::<i64>() as f64 / num as f64;

    // println!("mean: {mean}");
}