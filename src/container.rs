use crate::namespace::spawn_namespaced;
use crate::cgroup::setup_cgroup;

use std::path::Path;

use nix::unistd::{chroot, chdir};
use std::ffi::CString;

pub fn run_container(rootfs: String, command: String) {

    if !Path::new(&rootfs).exists() {
        panic!("rootfs does not exist");
    }

    let child_pid = spawn_namespaced(move || {

        println!("container init pid = {}", std::process::id());

        chroot(rootfs.as_str()).expect("chroot failed");
        chdir("/").expect("chdir failed");

        let cmd = CString::new(command).unwrap();

        // handle error manually
        if let Err(e) = nix::unistd::execvp(&cmd, &[cmd.clone()]) {
            eprintln!("execvp failed: {:?}", e);
            std::process::exit(1);
        }
    });

    setup_cgroup(child_pid.as_raw());

    println!("container started pid {}", child_pid);
}
