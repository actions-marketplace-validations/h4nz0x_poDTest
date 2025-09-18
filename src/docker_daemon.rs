use anyhow::{anyhow, Result};
use tokio::process::Command;

pub async fn check_docker_daemon() -> Result<()> {
    let output = Command::new("docker")
        .arg("info")
        .output()
        .await
        .map_err(|e| anyhow!("Failed to execute docker info: {}", e))?;

    if output.status.success() {
        Ok(())
    } else {
        Err(anyhow!(
            "Docker daemon check failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}