use ansi_term::Colour;
use anyhow::{anyhow, Context, Result};
use std::path::Path;
use tokio::process::Command;
use tokio::time::{self, Duration};
use super::image_build;
use super::print_header;

pub async fn test_docker_container(cli: &super::Cli) -> Result<(String, String, String)> {
    let image_name =
        std::env::var("IMAGE_NAME").unwrap_or_else(|_| "docker-test:latest".to_string());
    let health_check_url = format!("http://localhost:3000{}", cli.health_check_path);

    if !Path::new(&cli.dockerfile_path).exists() {
        println!(
            "{} {}",
            Colour::Red.paint("Dockerfile not found at:"),
            cli.dockerfile_path
        );
        return Err(anyhow!(
            "Dockerfile not found at {}",
            cli.dockerfile_path
        ));
    }
    println!(
        "{} {}",
        Colour::Yellow.paint("Dockerfile found at:"),
        cli.dockerfile_path
    );

    let build_context = Path::new(&cli.dockerfile_path)
        .parent()
        .ok_or_else(|| anyhow!("Invalid Dockerfile path: {}", cli.dockerfile_path))?
        .to_str()
        .ok_or_else(|| anyhow!("Invalid path encoding"))?;

    let dockerignore_path = format!("{}/.dockerignore", build_context);
    if !Path::new(&dockerignore_path).exists() {
        println!(
            "{} {}",
            Colour::Yellow.paint("Warning: .dockerignore not found at:"),
            dockerignore_path
        );
        println!(". Consider creating one with: .git, venv, __pycache__, *.log");
    } else {
        let contents = std::fs::read_to_string(&dockerignore_path)?;
        println!(
            "{}",
            Colour::Yellow.paint(".dockerignore contents:")
        );
        println!("{}", contents);
    }

    let image_id = image_build::build_image(
        &image_name,
        build_context,
        &cli.dockerfile_path,
        cli.build_timeout,
    )
    .await?;

    print_header::print_header("RUN CONTAINER");
    let container_name = run_container(&image_name, cli.port, 3000).await?;

    print_header::print_header("TEST CONTAINER");
    println!("{}", Colour::Yellow.paint("Testing Container..."));
    time::sleep(Duration::from_secs(10)).await;

    let client = reqwest::Client::new();
    println!(
        "{} {}",
        Colour::Yellow.paint("Testing health check endpoint:"),
        health_check_url
    );
    let mut attempts = 0;
    let max_attempts = cli.health_check_interval;
    while attempts < max_attempts {
        attempts += 1;
        println!(
            "{} {}/{}",
            Colour::Yellow.paint("Health check attempt:"),
            attempts, max_attempts
        );
        match time::timeout(
            Duration::from_secs(cli.health_check_timeout),
            client.get(&health_check_url).send(),
        )
        .await
        {
            Ok(Ok(response)) => {
                let status = response.status();
                let content = response.text().await?.chars().take(100).collect::<String>();
                println!(
                    "{} status_code={}, content={}",
                    Colour::Yellow.paint("Health check response:"),
                    status, content
                );
                if status.is_success() {
                    println!(
                        "{} {} endpoint returned 200",
                        Colour::Green.paint("Health check passed:"),
                        cli.health_check_path
                    );
                    return Ok((image_id, container_name, image_name));
                }
                if attempts == max_attempts {
                    return Err(anyhow!("Health check failed with status {}", status));
                }
            }
            Ok(Err(e)) => {
                println!(
                    "{} {}/{} failed: {}",
                    Colour::Red.paint("Health check attempt:"),
                    attempts, max_attempts, e
                );
                if attempts == max_attempts {
                    return Err(anyhow!("Health check failed: {}", e));
                }
            }
            Err(_) => {
                println!(
                    "{} {}/{} timed out after {} seconds",
                    Colour::Yellow.paint("Health check attempt:"),
                    attempts, max_attempts, cli.health_check_timeout
                );
                if attempts == max_attempts {
                    return Err(anyhow!(
                        "Health check timed out after {} attempts",
                        max_attempts
                    ));
                }
            }
        }
        time::sleep(Duration::from_secs(1)).await;
    }

    Err(anyhow!("Health check failed after {} attempts", max_attempts))
}

pub async fn run_container(image_name: &str, internal_port: u16, external_port: u16) -> Result<String> {
    println!(
        "{} {}",
        Colour::Yellow.paint("Checking for port conflicts on:"),
        external_port
    );
    let port_check = Command::new("docker")
        .args(["ps", "-a", "--format", "{{.Ports}}"])
        .output()
        .await
        .context("Failed to check Docker ports")?;
    if !port_check.status.success() {
        let stderr = String::from_utf8_lossy(&port_check.stderr);
        println!(
            "{} {}",
            Colour::Red.paint("Docker port check error:"),
            stderr
        );
        return Err(anyhow!("Failed to check ports: {}", stderr));
    }
    let port_output = String::from_utf8_lossy(&port_check.stdout);
    if port_output.contains(&format!(":{}", external_port)) {
        return Err(anyhow!("Port {} is already in use", external_port));
    }

    println!(
        "{} {}",
        Colour::Yellow.paint("Verifying image exists:"),
        image_name
    );
    let image_check = Command::new("docker")
        .args(["images", "-q", image_name])
        .output()
        .await
        .context("Failed to check image existence")?;
    if image_check.stdout.is_empty() {
        return Err(anyhow!("Image {} does not exist", image_name));
    }

    println!(
        "{} {}",
        Colour::Yellow.paint("Starting container from image:"),
        image_name
    );
    let container_name = image_name.replace(":", "_").replace("/", "_");
    println!(
        "{} {}",
        Colour::Yellow.paint("Assigning container name:"),
        container_name
    );

    let rm_output = Command::new("docker")
        .arg("rm")
        .arg("-f")
        .arg(&container_name)
        .output()
        .await;
    if let Ok(output) = rm_output {
        if !output.stderr.is_empty() {
            println!(
                "{} {}",
                Colour::Yellow.paint("Container removal warning:"),
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    let output = Command::new("docker")
        .arg("run")
        .arg("-d")
        .arg("--log-driver")
        .arg("json-file")
        .arg("--log-opt")
        .arg("max-size=10m")
        .arg("-e")
        .arg("PYTHONUNBUFFERED=1")
        .arg("-e")
        .arg("PYTHONIOENCODING=utf8")
        .arg("--name")
        .arg(&container_name)
        .arg("-p")
        .arg(format!("{}:{}", external_port, internal_port))
        .arg(image_name)
        .output()
        .await
        .context(format!("Failed to start container: {}", image_name))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        println!(
            "{} {}",
            Colour::Red.paint("Docker run error:"),
            stderr
        );
        return Err(anyhow!("Failed to start container: {}", stderr));
    }
    let container_id = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if container_id.is_empty() {
        return Err(anyhow!("Failed to start container: no container ID returned"));
    }
    println!(
        "{} {}",
        Colour::Green.paint("Container started:"),
        container_name
    );
    Ok(container_name)
}