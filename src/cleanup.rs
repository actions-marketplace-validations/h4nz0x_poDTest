use ansi_term::Colour;
use anyhow::{anyhow, Context, Result};
use std::os::unix::process::ExitStatusExt;
use std::process;
use tokio::process::Command;
use tokio::time::{sleep, Duration};

pub async fn cleanup_docker(image_id: &str, container_name: &str, image_name: &str) -> Result<()> {
    println!(
        "{} container_name=\"{}\", image_name=\"{}\", image_id=\"{}\"",
        Colour::Yellow.paint("Cleanup started:"),
        container_name,
        image_name,
        image_id
    );

    // Check Docker daemon
    let daemon_check = Command::new("docker").arg("info").output().await;
    if let Err(e) = daemon_check {
        println!(
            "{} {}. Ensure Docker is running and user has permissions.",
            Colour::Red.paint("Docker daemon check failed:"),
            e
        );
        return Err(anyhow!("Docker daemon inaccessible: {}", e));
    }
    let daemon_output = daemon_check.unwrap();
    if !daemon_output.status.success() {
        println!(
            "{} {}",
            Colour::Red.paint("Docker info failed:"),
            String::from_utf8_lossy(&daemon_output.stderr)
        );
        return Err(anyhow!("Docker daemon error"));
    }

    // Kill, stop, and remove container
    if !container_name.is_empty() {
        let container_exists = Command::new("docker")
            .args(["ps", "-a", "-q", "--filter", &format!("name=^{}$", container_name)])
            .output()
            .await
            .map(|o| !o.stdout.is_empty())
            .unwrap_or(false);
        println!(
            "{} {} exists: {}",
            Colour::Yellow.paint("Container:"),
            container_name,
            container_exists
        );

        if container_exists {
            for attempt in 1..=3 {
                println!(
                    "{} {} (attempt {}/3)",
                    Colour::Yellow.paint("Killing container:"),
                    container_name,
                    attempt
                );
                let kill_output = Command::new("docker")
                    .arg("kill")
                    .arg(container_name)
                    .output()
                    .await;
                match kill_output {
                    Ok(out) if out.status.success() => {
                        println!(
                            "{} {}",
                            Colour::Yellow.paint("Killed container:"),
                            container_name
                        );
                        break;
                    }
                    Ok(out) => {
                        println!(
                            "{} {}: {}",
                            Colour::Yellow.paint("Failed to kill container:"),
                            container_name,
                            String::from_utf8_lossy(&out.stderr)
                        );
                    }
                    Err(e) => {
                        println!(
                            "{} {}: {}",
                            Colour::Yellow.paint("Failed to kill container:"),
                            container_name,
                            e
                        );
                    }
                }
                if attempt < 3 {
                    println!(
                        "{} Retrying in 2 seconds...",
                        Colour::Yellow.paint("Warning:")
                    );
                    sleep(Duration::from_secs(2)).await;
                }
            }

            for attempt in 1..=3 {
                println!(
                    "{} {} (attempt {}/3)",
                    Colour::Yellow.paint("Stopping container:"),
                    container_name,
                    attempt
                );
                let stop_output = Command::new("docker")
                    .arg("stop")
                    .arg(container_name)
                    .output()
                    .await;
                match stop_output {
                    Ok(out) if out.status.success() => {
                        println!(
                            "{} {}",
                            Colour::Yellow.paint("Stopped container:"),
                            container_name
                        );
                        break;
                    }
                    Ok(out) => {
                        println!(
                            "{} {}: {}",
                            Colour::Yellow.paint("Failed to stop container:"),
                            container_name,
                            String::from_utf8_lossy(&out.stderr)
                        );
                    }
                    Err(e) => {
                        println!(
                            "{} {}: {}",
                            Colour::Yellow.paint("Failed to stop container:"),
                            container_name,
                            e
                        );
                    }
                }
                if attempt < 3 {
                    println!(
                        "{} Retrying in 2 seconds...",
                        Colour::Yellow.paint("Warning:")
                    );
                    sleep(Duration::from_secs(2)).await;
                }
            }

            for attempt in 1..=3 {
                println!(
                    "{} {} (attempt {}/3)",
                    Colour::Yellow.paint("Force removing container:"),
                    container_name,
                    attempt
                );
                let rm_output = Command::new("docker")
                    .args(["rm", "-f"])
                    .arg(container_name)
                    .output()
                    .await;
                match rm_output {
                    Ok(out) if out.status.success() => {
                        println!(
                            "{} {}",
                            Colour::Yellow.paint("Removed container:"),
                            container_name
                        );
                        break;
                    }
                    Ok(out) => {
                        println!(
                            "{} {}: {}",
                            Colour::Yellow.paint("Failed to remove container:"),
                            container_name,
                            String::from_utf8_lossy(&out.stderr)
                        );
                    }
                    Err(e) => {
                        println!(
                            "{} {}: {}",
                            Colour::Yellow.paint("Failed to remove container:"),
                            container_name,
                            e
                        );
                    }
                }
                if attempt < 3 {
                    println!(
                        "{} Retrying in 2 seconds...",
                        Colour::Yellow.paint("Warning:")
                    );
                    sleep(Duration::from_secs(2)).await;
                }
            }
        } else {
            println!(
                "{} {} does not exist, skipping removal.",
                Colour::Yellow.paint("Container:"),
                container_name
            );
        }
    }

    // Remove image by ID
    if !image_id.is_empty() {
        for attempt in 1..=3 {
            let image_exists = Command::new("docker")
                .args(["images", "-q", image_id])
                .output()
                .await
                .map(|o| !o.stdout.is_empty())
                .unwrap_or(false);
            println!(
                "{} {} exists: {} (attempt {}/3)",
                Colour::Yellow.paint("Image ID:"),
                image_id,
                image_exists,
                attempt
            );

            if image_exists {
                println!(
                    "{} {}",
                    Colour::Yellow.paint("Removing image by ID:"),
                    image_id
                );
                let output = Command::new("docker")
                    .args(["rmi", "-f", image_id])
                    .output()
                    .await;
                match output {
                    Ok(out) if out.status.success() => {
                        println!(
                            "{} {}",
                            Colour::Yellow.paint("Image removed (ID:"),
                            image_id
                        );
                        break;
                    }
                    Ok(out) => {
                        println!(
                            "{} {}: {}",
                            Colour::Yellow.paint("Failed to remove image (ID:"),
                            image_id,
                            String::from_utf8_lossy(&out.stderr)
                        );
                    }
                    Err(e) => {
                        println!(
                            "{} {}: {}",
                            Colour::Yellow.paint("Failed to remove image (ID:"),
                            image_id,
                            e
                        );
                    }
                }
                if attempt < 3 {
                    println!(
                        "{} Retrying in 2 seconds...",
                        Colour::Yellow.paint("Warning:")
                    );
                    sleep(Duration::from_secs(2)).await;
                }
            } else {
                break;
            }
        }
    }

    // Remove image by name
    if !image_name.is_empty() {
        for attempt in 1..=3 {
            let name_exists = Command::new("docker")
                .args(["images", "-q", image_name])
                .output()
                .await
                .map(|o| !o.stdout.is_empty())
                .unwrap_or(false);
            println!(
                "{} {} exists: {} (attempt {}/3)",
                Colour::Yellow.paint("Image name:"),
                image_name,
                name_exists,
                attempt
            );

            if name_exists {
                println!(
                    "{} {}",
                    Colour::Yellow.paint("Removing image by name:"),
                    image_name
                );
                let output = Command::new("docker")
                    .args(["rmi", "-f", image_name])
                    .output()
                    .await;
                match output {
                    Ok(out) if out.status.success() => {
                        println!(
                            "{} {}",
                            Colour::Yellow.paint("Image removed (name:"),
                            image_name
                        );
                        break;
                    }
                    Ok(out) => {
                        println!(
                            "{} {}: {}",
                            Colour::Yellow.paint("Failed to remove image (name:"),
                            image_name,
                            String::from_utf8_lossy(&out.stderr)
                        );
                    }
                    Err(e) => {
                        println!(
                            "{} {}: {}",
                            Colour::Yellow.paint("Failed to remove image (name:"),
                            image_name,
                            e
                        );
                    }
                }
                if attempt < 3 {
                    println!(
                        "{} Retrying in 2 seconds...",
                        Colour::Yellow.paint("Warning:")
                    );
                    sleep(Duration::from_secs(2)).await;
                }
            } else {
                break;
            }
        }
    }

    // Remove default image docker-test:latest
    for attempt in 1..=3 {
        let default_image_exists = Command::new("docker")
            .args(["images", "-q", "docker-test:latest"])
            .output()
            .await
            .map(|o| !o.stdout.is_empty())
            .unwrap_or(false);
        println!(
            "{} docker-test:latest exists: {} (attempt {}/3)",
            Colour::Yellow.paint("Image:"),
            default_image_exists,
            attempt
        );

        if default_image_exists {
            println!(
                "{}",
                Colour::Yellow.paint("Removing image docker-test:latest...")
            );
            let output = Command::new("docker")
                .args(["rmi", "-f", "docker-test:latest"])
                .output()
                .await;
            match output {
                Ok(out) if out.status.success() => {
                    println!(
                        "{}",
                        Colour::Yellow.paint("Image removed (docker-test:latest):")
                    );
                    println!("{}", String::from_utf8_lossy(&out.stdout));
                    break;
                }
                Ok(out) => {
                    println!(
                        "{}: {}",
                        Colour::Yellow.paint("Failed to remove image (docker-test:latest):"),
                        String::from_utf8_lossy(&out.stderr)
                    );
                }
                Err(e) => {
                    println!(
                        "{}: {}",
                        Colour::Yellow.paint("Failed to remove image (docker-test:latest):"),
                        e
                    );
                }
            }
            if attempt < 3 {
                println!(
                    "{} Retrying in 2 seconds...",
                    Colour::Yellow.paint("Warning:")
                );
                sleep(Duration::from_secs(2)).await;
            }
        } else {
            println!(
                "{}",
                Colour::Yellow.paint("Image docker-test:latest does not exist, skipping removal.")
            );
            break;
        }
    }

    // Clean up BuildKit containers
    println!("{}", Colour::Yellow.paint("Cleaning up BuildKit containers..."));
    let buildkit_output = Command::new("docker")
        .args([
            "ps",
            "-a",
            "-q",
            "--filter",
            "ancestor=moby/buildkit:buildx-stable-1",
        ])
        .args(["--filter", "name=buildx_buildkit_"])
        .output()
        .await
        .context("Failed to list BuildKit containers")?;
    let buildkit_output_str = String::from_utf8_lossy(&buildkit_output.stdout);
    let buildkit_container_ids = buildkit_output_str.trim().lines().collect::<Vec<_>>();
    if !buildkit_container_ids.is_empty() {
        println!(
            "{} {}",
            Colour::Yellow.paint("Found BuildKit containers:"),
            buildkit_container_ids.join(", ")
        );
        for id in buildkit_container_ids {
            let stop_output = Command::new("docker")
                .arg("stop")
                .arg(id)
                .output()
                .await
                .context(format!("Failed to stop BuildKit container {}", id))?;
            if stop_output.status.success() {
                println!(
                    "{} {}",
                    Colour::Yellow.paint("Stopped BuildKit container:"),
                    id
                );
            } else {
                println!(
                    "{} {}: {}",
                    Colour::Yellow.paint("Failed to stop BuildKit container:"),
                    id,
                    String::from_utf8_lossy(&stop_output.stderr)
                );
            }

            let rm_output = Command::new("docker")
                .arg("rm")
                .arg("-f")
                .arg(id)
                .output()
                .await
                .context(format!("Failed to remove BuildKit container {}", id))?;
            if rm_output.status.success() {
                println!(
                    "{} {}",
                    Colour::Yellow.paint("Removed BuildKit container:"),
                    id
                );
            } else {
                println!(
                    "{} {}: {}",
                    Colour::Yellow.paint("Failed to remove BuildKit container:"),
                    id,
                    String::from_utf8_lossy(&rm_output.stderr)
                );
            }
        }
    } else {
        println!("{}", Colour::Yellow.paint("No BuildKit containers found."));
    }

    // Clean up dangling images
    println!("{}", Colour::Yellow.paint("Cleaning up dangling images..."));
    let dangling_output = Command::new("docker")
        .args(["images", "-f", "dangling=true", "-q"])
        .output()
        .await
        .context("Failed to list dangling images")?;
    let dangling_str = String::from_utf8_lossy(&dangling_output.stdout);
    let dangling_image_ids = dangling_str.trim().lines().collect::<Vec<_>>();
    if !dangling_image_ids.is_empty() {
        println!(
            "{} {}",
            Colour::Yellow.paint("Found dangling images:"),
            dangling_image_ids.join(", ")
        );
        let output = Command::new("docker")
            .args(["rmi", "-f"])
            .args(&dangling_image_ids)
            .output()
            .await
            .context("Failed to remove dangling images")?;
        println!(
            "{}",
            Colour::Yellow.paint("Dangling images remove output:")
        );
        println!("{}", String::from_utf8_lossy(&output.stdout));
        if !output.stderr.is_empty() {
            println!(
                "{}",
                Colour::Yellow.paint("Dangling images remove warning:")
            );
            println!("{}", String::from_utf8_lossy(&output.stderr));
        }
    } else {
        println!("{}", Colour::Yellow.paint("No dangling images found."));
    }

    // Prune dangling images
    println!("{}", Colour::Yellow.paint("Pruning dangling images..."));
    let prune_output = Command::new("docker")
        .args(["image", "prune", "-f"])
        .output()
        .await
        .context("Failed to prune dangling images")?;
    println!(
        "{}",
        Colour::Yellow.paint("Image prune output:")
    );
    println!("{}", String::from_utf8_lossy(&prune_output.stdout));
    if !prune_output.stderr.is_empty() {
        println!(
            "{}",
            Colour::Yellow.paint("Image prune warning:")
        );
        println!("{}", String::from_utf8_lossy(&prune_output.stderr));
    }

    // Final check for remaining resources
    let container_exists = Command::new("docker")
        .args(["ps", "-a", "-q", "--filter", &format!("name=^{}$", container_name)])
        .output()
        .await
        .map(|o| !o.stdout.is_empty())
        .unwrap_or(false);
    let image_exists = Command::new("docker")
        .args(["images", "-q", image_name])
        .output()
        .await
        .map(|o| !o.stdout.is_empty())
        .unwrap_or(false);
    let default_image_exists = Command::new("docker")
        .args(["images", "-q", "docker-test:latest"])
        .output()
        .await
        .map(|o| !o.stdout.is_empty())
        .unwrap_or(false);
    let dangling_exists = Command::new("docker")
        .args(["images", "-f", "dangling=true", "-q"])
        .output()
        .await
        .map(|o| !o.stdout.is_empty())
        .unwrap_or(false);

    if container_exists || image_exists || default_image_exists || dangling_exists {
        println!(
            "{} container_exists={}, image_exists={}, default_image_exists={}, dangling_exists={}",
            Colour::Yellow.paint("Warning: Resources remain after cleanup:"),
            container_exists,
            image_exists,
            default_image_exists,
            dangling_exists
        );
        if container_exists {
            let ps_output = Command::new("docker")
                .args(["ps", "-a"])
                .output()
                .await
                .unwrap_or_else(|_| process::Output {
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                    status: process::ExitStatus::from_raw(1),
                });
            println!("{}", Colour::Yellow.paint("Remaining containers:"));
            println!("{}", String::from_utf8_lossy(&ps_output.stdout));
        }
        if image_exists || default_image_exists || dangling_exists {
            let images_output = Command::new("docker")
                .args(["images"])
                .output()
                .await
                .unwrap_or_else(|_| process::Output {
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                    status: process::ExitStatus::from_raw(1),
                });
            println!("{}", Colour::Yellow.paint("Remaining images:"));
            println!("{}", String::from_utf8_lossy(&images_output.stdout));
        }
        return Err(anyhow!("Failed to clean up all Docker resources"));
    }

    println!("{}", Colour::Green.paint("Cleanup completed successfully"));
    Ok(())
}