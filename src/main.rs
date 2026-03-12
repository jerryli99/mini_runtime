mod container;
mod namespace;
mod cgroup;

use std::env;
use container::run_container;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 4 {
        println!("Usage: mini_runtime run <rootfs> <command>");
        println!("\nExample:");
        println!("  sudo ./mini_runtime run ./rootfs /bin/sh");
        return;
    }

    // Check if running as root (required for cgroups and namespaces)
    if !nix::unistd::getuid().is_root() {
        eprintln!("Warning: This program needs root privileges to create namespaces and cgroups.");
        eprintln!("Please run with sudo.");
    }

    match args[1].as_str() {
        "run" => {
            let rootfs = args[2].clone();
            let command = args[3].clone();
            run_container(rootfs, command);
        }
        _ => {
            println!("Unknown command: {}", args[1]);
            println!("Usage: mini_runtime run <rootfs> <command>");
        }
    }
}