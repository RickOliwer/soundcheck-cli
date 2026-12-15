use clap::Parser;

#[derive(Parser)]
struct Args {
    url: String,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    println!("Checking: {}", args.url);

    let html = reqwest::blocking::get(&args.url)?.text()?;
    println!("Got {} characters", html.len());

    Ok(())
}
