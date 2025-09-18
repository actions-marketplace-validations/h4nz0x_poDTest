use ansi_term::Colour;
use anyhow::{anyhow, Context, Result};
use tokio::process::Command;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};

pub async fn build_image(
    image_name: &str,
    build_context: &str,
    dockerfile_path: &str,
    build_timeout: u64,
) -> Result<String> {
    println!(
        "{} {}",
        Colour::Yellow.paint("Starting Docker image build for:"),
        image_name
    );
    let mut child = Command::new("docker")
        .arg("build")
        .arg("-t")
        .arg(image_name)
        .arg("-f")
        .arg(dockerfile_path)
        .arg(build_context)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Failed to start docker build")?;

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| anyhow!("Failed to capture stdout"))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| anyhow!("Failed to capture stderr"))?;

    let stdout_task = tokio::spawn(async move {
        let mut reader = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = reader.next_line().await {
            println!("{} {}", Colour::Yellow.paint("Build log:"), line);
        }
    });

    let stderr_task = tokio::spawn(async move {
        let mut reader = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = reader.next_line().await {
            println!("{} {}", Colour::Yellow.paint("Build log:"), line);
        }
    });

    let status = tokio::time::timeout(tokio::time::Duration::from_secs(build_timeout), child.wait())
        .await
        .map_err(|_| anyhow!("Docker build timed out after {} seconds", build_timeout))?;
    let status = status?;
    if !status.success() {
        return Err(anyhow!("Docker build failed with status: {}", status));
    }

    stdout_task.await.unwrap_or(());
    stderr_task.await.unwrap_or(());

    let output = Command::new("docker")
        .arg("images")
        .arg("--no-trunc")
        .arg("--format")
        .arg("{{.ID}}")
        .arg(image_name)
        .output()
        .await
        .context("Failed to get image ID")?;
    let image_id = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if image_id.is_empty() {
        return Err(anyhow!("Failed to get image ID"));
    }
    println!(
        "{} {} with ID: {}",
        Colour::Green.paint("Docker image built successfully:"),
        image_name, image_id
    );
    Ok(image_id)
}