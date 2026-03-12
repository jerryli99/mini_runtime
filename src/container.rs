use crate::namespace::spawn_namespaced;
use crate::cgroup::setup_cgroup;

use std::path::Path;
use std::ffi::CString;

use nix::unistd::{chroot, chdir};
use nix::sys::wait::waitpid;
use nix::mount::{mount, MsFlags};//umount
// use nix::mount::umount2;
use nix::unistd::sethostname;
// use std::ffi::OsString;

pub fn run_container(rootfs: String, command: String) {
    if !Path::new(&rootfs).exists() {
        panic!("rootfs does not exist: {}", rootfs);
    }

    println!("Starting container with rootfs: {}, command: {}", rootfs, command);

    let child_pid = spawn_namespaced(move || {
        println!("[container] init process started with PID: {}", std::process::id());
        
        // Mount /proc before chroot (using host's /proc)
        // First, create /proc directory in rootfs if it doesn't exist
        let proc_path = format!("{}/proc", rootfs);
        if !Path::new(&proc_path).exists() {
            std::fs::create_dir_all(&proc_path).expect("failed to create /proc directory");
        }
        
        // Mount proc filesystem
        if let Err(e) = mount(
            Some("proc"),
            proc_path.as_str(),
            Some("proc"),
            MsFlags::MS_NOSUID | MsFlags::MS_NOEXEC | MsFlags::MS_NODEV,
            None::<&str>,
        ) {
            eprintln!("[container] failed to mount /proc: {:?}", e);
            std::process::exit(1);
        }
        
        // Also mount /dev (minimal)
        let dev_path = format!("{}/dev", rootfs);
        if !Path::new(&dev_path).exists() {
            std::fs::create_dir_all(&dev_path).expect("failed to create /dev directory");
        }
        
        // Mount a minimal devtmpfs
        if let Err(e) = mount(
            Some("devtmpfs"),
            dev_path.as_str(),
            Some("devtmpfs"),
            MsFlags::MS_NOSUID,
            None::<&str>,
        ) {
            eprintln!("[container] warning: failed to mount /dev: {:?}", e);
            // Continue anyway, /dev might not be critical
        }
        
        //--------------
        // 1. Mount /etc with network configs
        let etc_path = format!("{}/etc", rootfs);
        if !Path::new(&etc_path).exists() {
            std::fs::create_dir_all(&etc_path).expect("failed to create /etc directory");
        }

        // 2. Handle resolv.conf (DNS)
        let host_resolv = "/etc/resolv.conf";
        let container_resolv = format!("{}/etc/resolv.conf", rootfs);

        if Path::new(host_resolv).exists() {
            // Touch the file if it doesn't exist
            std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .open(&container_resolv)
                .ok();
            
            // Bind mount
            let _ = mount(
                Some(host_resolv),
                container_resolv.as_str(),
                None::<&str>,
                MsFlags::MS_BIND,
                None::<&str>,
            );
        }

        // 3. Handle hosts file (optional but nice)
        let host_hosts = "/etc/hosts";
        let container_hosts = format!("{}/etc/hosts", rootfs);

        if Path::new(host_hosts).exists() {
            std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .open(&container_hosts)
                .ok();
            
            let _ = mount(
                Some(host_hosts),
                container_hosts.as_str(),
                None::<&str>,
                MsFlags::MS_BIND,
                None::<&str>,
            );
        }

        // 4. Handle nsswitch.conf (name service switch)
        let host_nsswitch = "/etc/nsswitch.conf";
        let container_nsswitch = format!("{}/etc/nsswitch.conf", rootfs);

        if Path::new(host_nsswitch).exists() {
            std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .open(&container_nsswitch)
                .ok();
            
            let _ = mount(
                Some(host_nsswitch),
                container_nsswitch.as_str(),
                None::<&str>,
                MsFlags::MS_BIND,
                None::<&str>,
            );
        }

        // 5. Also mount /etc/services if needed
        let host_services = "/etc/services";
        let container_services = format!("{}/etc/services", rootfs);

        if Path::new(host_services).exists() {
            std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .open(&container_services)
                .ok();
            
            let _ = mount(
                Some(host_services),
                container_services.as_str(),
                None::<&str>,
                MsFlags::MS_BIND,
                None::<&str>,
            );
        }

        // Set a custom hostname for the container
        let hostname = "container";
        if let Err(e) = sethostname(hostname) {
            eprintln!("[container] warning: couldn't set hostname: {}", e);
        }

        //--------------
        // Now chroot
        let rootfs_path = rootfs.as_str();
        if let Err(e) = chroot(rootfs_path) {
            eprintln!("[container] chroot failed: {:?}", e);
            std::process::exit(1);
        }
        
        if let Err(e) = chdir("/") {
            eprintln!("[container] chdir failed: {:?}", e);
            std::process::exit(1);
        }
        
        println!("[container] chroot successful, executing command...");
        
        // Prepare and execute command
        let cmd = match CString::new(command.clone()) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("[container] invalid command: {:?}", e);
                std::process::exit(1);
            }
        };

        match nix::unistd::execvp(&cmd, &[cmd.clone()]) {
            Ok(_) => unreachable!(),
            Err(e) => {
                eprintln!("[container] execvp failed: {:?}", e);
                std::process::exit(1);
            }
        }
    });

    println!("[host] container child process created with PID: {}", child_pid);
    setup_cgroup(child_pid);
    
    println!("[host] container started, waiting for exit...");
    
    match waitpid(child_pid, None) {
        Ok(status) => {
            println!("[host] container {} exited with status: {:?}", child_pid, status);
            
            // // Cleanup mounts (optional - they'll be cleaned up when container exits anyway)
            // // This is more for learning purposes
            // let proc_path = format!("{}/proc", rootfs);
            // let _ = umount(proc_path.as_str());
        },
        Err(e) => eprintln!("[host] failed to wait for container: {}", e),
    }
}