use hybrid_ai_cli_rs::config::AppConfig;
use hybrid_ai_cli_rs::parse_args;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let config = AppConfig::default();

    match parse_args(&args, &config) {
        Ok(parsed) => {
            println!("Rust scaffold ready");
            println!("local model: {}", parsed.local_model);
            println!("cloud model: {}", parsed.cloud_model);
            println!("command: {:?}", parsed.command);
        }
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
