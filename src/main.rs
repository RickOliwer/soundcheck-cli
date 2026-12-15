use clap::Parser;
use scraper::{Html, Selector};

#[derive(Parser)]
struct Args {
    url: String,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    println!("Checking: {}", args.url);

    let html = reqwest::blocking::get(&args.url)?.text()?;
    println!("Got {} characters", html.len());

    let doc = Html::parse_document(&html);
    let selector = Selector::parse(r#"script[type="application/ld+json"]"#).unwrap();

    for script in doc.select(&selector){
        let raw = script.inner_html();
        match serde_json::from_str::<serde_json::Value>(&raw){
            Ok(json) => {
                println!("✓ Valid: {}", json["@type"]);

                if json["@type"] == "Product" && json["name"].is_null() {
                    println!("  ✗ Product is missing required field: name");
                }
            },
            Err(e) => println!("✗ Invalid JSON: {}", e),
        }
    }

    Ok(())
}
