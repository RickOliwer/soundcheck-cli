use clap::Parser;

#[derive(Parser)]
struct Args {
    url: String,
}

fn main() {
    let args = Args::parse();
    println!("Checking: {}", args.url);
}
