mod container;
mod namespace;
mod cgroup;

use std::env;
use container::run_container;

fn main() {

    let args: Vec<String> = env::args().collect();

    if args.len() < 4 {
        println!("Usage: mini_runtime run <rootfs> <command>");
        return;
    }

    if args[1] == "run" {
        run_container(args[2].clone(), args[3].clone());
    }
}
