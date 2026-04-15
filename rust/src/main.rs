mod cloud_handler;
mod local_handler;
mod ollama;
mod router;
mod urls;

use std::io::{self, Write};

use clap::{Parser, Subcommand};
use colored::Colorize;
use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};
use inquire::Text;
use router::IntendedTarget;

fn ollama_host() -> String {
    std::env::var("OLLAMA_HOST").unwrap_or_else(|_| ollama::DEFAULT_OLLAMA_HOST.to_string())
}

fn spinner(msg: impl Into<std::borrow::Cow<'static, str>>) -> ProgressBar {
    let pb = ProgressBar::new_spinner();
    pb.set_draw_target(ProgressDrawTarget::stderr_with_hz(10));
    pb.set_style(
        ProgressStyle::with_template("{spinner:.cyan} {wide_msg}")
            .unwrap()
            .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]),
    );
    pb.set_message(msg);
    pb.enable_steady_tick(std::time::Duration::from_millis(80));
    pb
}

#[derive(Parser)]
#[command(name = "hyai")]
#[command(
    about = "Hybrid AI CLI — routes queries to local or cloud models",
    version = "1.0.0"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start an interactive chat session
    Chat {
        #[arg(short = 'l', long = "local-model", default_value = "llama3.2")]
        local_model: String,
        #[arg(short = 'c', long = "cloud-model", default_value = "gpt-4o")]
        cloud_model: String,
    },
    /// Ask a single question and get a routed response
    Ask {
        query: String,
        #[arg(short = 'l', long = "local-model", default_value = "llama3.2")]
        local_model: String,
        #[arg(short = 'c', long = "cloud-model", default_value = "gpt-4o")]
        cloud_model: String,
    },
}

async fn route_and_answer(user_prompt: &str, local_model: &str, cloud_model: &str, host: &str) {
    let routing_pb = spinner("Routing query...");
    let intent = router::determine_intent(user_prompt, local_model, host).await;
    routing_pb.finish_and_clear();
    let route_label = match intent {
        IntendedTarget::Local => "LOCAL".green(),
        IntendedTarget::Cloud => "CLOUD".blue(),
    };
    println!("Routed to: {}", route_label);

    let target_word = match intent {
        IntendedTarget::Local => "LOCAL",
        IntendedTarget::Cloud => "CLOUD",
    };
    let exec_pb = spinner(format!("Generating response via {}...", target_word));
    let result = match intent {
        IntendedTarget::Local => {
            local_handler::run_local_model(user_prompt, local_model, host).await
        }
        IntendedTarget::Cloud => cloud_handler::run_cloud_model(user_prompt, cloud_model).await,
    };

    match result {
        Ok(response) => {
            exec_pb.finish_and_clear();
            println!("\n{} {}\n", "AI:".magenta(), response);
        }
        Err(e) => {
            exec_pb.finish_and_clear();
            eprintln!("{}", "Failed to process request.".red());
            eprintln!("{}", e.to_string().red());
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    let host = ollama_host();

    let cli = Cli::parse();
    match cli.command {
        Commands::Chat {
            local_model,
            cloud_model,
        } => {
            println!("{}", "Welcome to the Hybrid AI CLI!".cyan().bold());
            println!(
                "{}",
                format!(
                    "Local Model: {} | Cloud Model: {}",
                    local_model, cloud_model
                )
                .bright_black()
            );
            println!("{}", r#"Type "exit" or "quit" to stop."#.bright_black());
            println!();

            loop {
                let user_prompt = match Text::new("You:").prompt() {
                    Ok(s) => s,
                    Err(_) => break,
                };
                let lower = user_prompt.to_lowercase();
                if lower == "exit" || lower == "quit" {
                    break;
                }
                if user_prompt.trim().is_empty() {
                    continue;
                }

                route_and_answer(&user_prompt, &local_model, &cloud_model, &host).await;
            }
        }
        Commands::Ask {
            query,
            local_model,
            cloud_model,
        } => {
            route_and_answer(&query, &local_model, &cloud_model, &host).await;
        }
    }

    let _ = io::stdout().flush();
    Ok(())
}
