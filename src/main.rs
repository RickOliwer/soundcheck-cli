use clap::Parser;
use scraper::{Html, Selector};

#[derive(Parser)]
struct Args {
    url: String,
}

enum Severity {
    Error,
    Warning,
}

struct Issue {
    severity: Severity,
    message: String,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    println!("Checking: {}", args.url);

    let html = reqwest::blocking::get(&args.url)?.text()?;
    println!("Got {} characters", html.len());

    let doc = Html::parse_document(&html);
    let selector = Selector::parse(r#"script[type="application/ld+json"]"#).unwrap();
    let mut errors = 0;
    for script in doc.select(&selector) {
        let raw = script.inner_html();
        match serde_json::from_str::<serde_json::Value>(&raw) {
            Ok(json) => {
                println!("✓ Valid: {}", json["@type"]);
                for issue in check_product(&json) {
                    println!("  ✗ {}", issue.message);
                    errors += 1;
                }
            }
            Err(e) => {
                println!("✗ Invalid JSON: {}", e);
                errors += 1;
            }
        }
    }

    if errors > 0 {
        println!("\n{} error(s) found", errors);
        std::process::exit(1);
    }

    println!("\nAll good ✓");
    Ok(())
}

// 2. new function, placed after main's closing }
fn check_product(json: &serde_json::Value) -> Vec<Issue> {
    let mut issues = Vec::new();

    if json["@type"] == "Product" && json["name"].is_null() {
        issues.push(Issue {
            severity: Severity::Error,
            message: "Product is missing required field: name".to_string(),
        });
    }

    issues
}
