use anyhow::Result;
use sysinfo::{Disks, System};
use ansi_term::Colour;

pub fn check_system_resources() -> Result<()> {
    let mut system = System::new_all();
    system.refresh_all();

    if let Some(disk) = Disks::new_with_refreshed_list().into_iter().next() {
        let total = disk.total_space() as f64 / 1024.0 / 1024.0 / 1024.0;
        let used = (disk.total_space() - disk.available_space()) as f64 / 1024.0 / 1024.0 / 1024.0;
        let free = disk.available_space() as f64 / 1024.0 / 1024.0 / 1024.0;
        println!(
            "{} {:.2} GB, {:.2} GB, {:.2} GB",
            Colour::Yellow.paint("Disk space: Total ="),
            total, used, free
        );
        if free < 1.0 {
            println!(
                "{}",
                Colour::Blue.paint("Warning: Low disk space (<1 GB free)")
            );
        }
    }

    let free_memory = system.free_memory() as f64 / 1024.0 / 1024.0;
    println!(
        "{} {:.2} MB",
        Colour::Yellow.paint("Available memory:"),
        free_memory
    );
    if free_memory < 500.0 {
        println!(
            "{}",
            Colour::Blue.paint("Warning: Low memory (<500 MB available)")
        );
    }

    Ok(())
}