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
        println!("Found JSON-LD:\n{}", script.inner_html());
    }

    Ok(())
}
