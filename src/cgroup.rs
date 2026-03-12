use std::fs::{create_dir_all, write};
use std::path::Path;
use nix::unistd::Pid;

pub fn setup_cgroup(pid: Pid) {
    let cg_path = "/sys/fs/cgroup/mini_runtime";
    
    // Check if cgroup v2 is mounted
    if !Path::new("/sys/fs/cgroup/cgroup.controllers").exists() {
        eprintln!("Warning: cgroup v2 might not be mounted");
    }

    // Create cgroup directory if it doesn't exist
    if !Path::new(cg_path).exists() {
        match create_dir_all(cg_path) {
            Ok(_) => println!("Created cgroup at {}", cg_path),
            Err(e) => {
                eprintln!("Failed to create cgroup: {}. Do you have root privileges?", e);
                return;
            }
        }
    }

    // Set memory limit (100MB)
    if let Err(e) = write(format!("{}/memory.max", cg_path), "104857600") {
        eprintln!("Failed to set memory limit: {}. Check if cgroup is writable.", e);
    }

    // Set process limit (32 processes)
    if let Err(e) = write(format!("{}/pids.max", cg_path), "32") {
        eprintln!("Failed to set pids limit: {}", e);
    }

    // Add process to cgroup
    if let Err(e) = write(format!("{}/cgroup.procs", cg_path), pid.to_string()) {
        eprintln!("Failed to attach process to cgroup: {}", e);
    } else {
        println!("Attached process {} to cgroup", pid);
    }
}

// Optional: Clean up cgroup when container exits
// pub fn cleanup_cgroup() {
//     let cg_path = "/sys/fs/cgroup/mini_runtime";
//     let _ = std::fs::remove_dir(cg_path);
// }