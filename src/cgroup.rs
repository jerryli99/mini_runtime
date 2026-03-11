use std::fs::{create_dir_all, write};
use std::path::Path;

pub fn setup_cgroup(pid: i32) {

    let cg_path = "/sys/fs/cgroup/mini_runtime";

    if !Path::new(cg_path).exists() {
        create_dir_all(cg_path).expect("failed to create cgroup");
    }

    write(format!("{}/memory.max", cg_path), "104857600")
        .expect("failed to set memory");

    write(format!("{}/pids.max", cg_path), "32")
        .expect("failed to set pids");

    write(format!("{}/cgroup.procs", cg_path), pid.to_string())
        .expect("failed to attach process");
}
