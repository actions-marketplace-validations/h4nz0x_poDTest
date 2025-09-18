use ansi_term::Colour;
use anyhow::{anyhow, Context, Result};
use clap::Parser;
mod cleanup;
mod container;
mod docker_daemon;
mod image_build;
mod print_header;
mod get_sys_resources;

#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
pub struct Cli {
    /// Path to the Dockerfile
    #[clap(long, default_value = "./Dockerfile")]
    dockerfile_path: String,

    /// Port to expose (internal port)
    #[clap(long, default_value_t = 8000)]
    port: u16,

    /// Health check endpoint path
    #[clap(long, default_value = "/health")]
    health_check_path: String,

    /// Timeout for health check in seconds
    #[clap(long, default_value_t = 10)]
    health_check_timeout: u64,

    /// Number of health check attempts
    #[clap(long, default_value_t = 5)]
    health_check_interval: u64,

    /// Timeout for image build in seconds
    #[clap(long, default_value_t = 300)]
    build_timeout: u64,

    /// Enable hot-fix mode (true/false)
    #[clap(long, default_value = None)]
    hot_fix: Option<bool>,
}

#[tokio::main]
async fn main() -> Result<()> {
    print_header::print_header("STARTING DOCKER TEST");
    let cli = Cli::parse();

    println!(
        "{} dockerfile_path=\"{}\", port={}, health_check_path=\"{}\", health_check_timeout={}, health_check_interval={}, build_timeout={}, hot_fix={:?}",
        Colour::Yellow.paint("Configuration:"),
        cli.dockerfile_path, cli.port, cli.health_check_path, cli.health_check_timeout, cli.health_check_interval, cli.build_timeout, cli.hot_fix
    );

    if let Some(true) = cli.hot_fix {
        println!(
            "{} Enabled. Skipping execution...",
            Colour::Yellow.paint("Hot-fix mode:")
        );
        println!("{}", Colour::Green.paint("Docker test marked as successful due to (hot-fix) mode enabled"));
        return Ok(());
    } else {
        println!(
            "{} Disabled or not specified. Proceeding as normal.",
            Colour::Yellow.paint("Hot-fix mode:")
        );
    }

    let daemon_check = docker_daemon::check_docker_daemon().await;
    if let Err(e) = daemon_check {
        println!(
            "{} {}. Ensure Docker is running and user has permissions (try 'sudo' or add user to 'docker' group).",
            Colour::Red.paint("Docker daemon check failed:"),
            e
        );
        return Err(anyhow!("Docker daemon inaccessible: {}", e));
    }

    print_header::print_header("SYSTEM RESOURCES CHECK");
    get_sys_resources::check_system_resources()?;

    print_header::print_header("BUILD AND TEST CONTAINER");
    let result = container::test_docker_container(&cli).await;
    let (image_id, container_name, image_name) = match result {
        Ok(tuple) => tuple,
        Err(e) => {
            println!("{}", Colour::Red.paint(format!("Test failed: {}", e)));
            // Attempt cleanup with default values
            let cleanup_result = cleanup::cleanup_docker("", "docker-test_latest", "docker-test:latest")
                .await
                .context("Failed to clean up Docker resources after test failure");
            if let Err(cleanup_err) = cleanup_result {
                println!("{}", Colour::Red.paint(format!("Cleanup failed: {}", cleanup_err)));
            }
            return Err(e);
        }
    };

    println!(
        "{} image_id=\"{}\", container_name=\"{}\", image_name=\"{}\"",
        Colour::Yellow.paint("Cleanup parameters:"),
        image_id, container_name, image_name
    );

    print_header::print_header("CLEANUP");
    cleanup::cleanup_docker(&image_id, &container_name, &image_name)
        .await
        .context("Failed to clean up Docker resources")?;

    println!("{}", Colour::Green.paint("Docker test completed successfully"));
    Ok(())
}