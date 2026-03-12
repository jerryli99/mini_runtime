use nix::sched::{clone, CloneFlags};
use nix::unistd::Pid;

const STACK_SIZE: usize = 1024 * 1024;

pub fn spawn_namespaced<F>(func: F) -> Pid
where
    F: FnOnce() + Send + 'static,
{
    let mut stack: Vec<u8> = vec![0; STACK_SIZE];
    
    // For nix::clone, we need to pass the stack as &mut [u8]
    // The function will handle the stack pointer internally
    
    let mut func_option = Some(func);
    
    let cb = Box::new(move || -> isize {
        if let Some(f) = func_option.take() {
            f();
        }
        0
    });

    unsafe {
        clone(
            cb,
            &mut stack[..], // Pass the whole stack slice
            CloneFlags::CLONE_NEWPID
                | CloneFlags::CLONE_NEWUTS
                | CloneFlags::CLONE_NEWNS
                | CloneFlags::CLONE_NEWIPC, // Added for better isolation
            Some(libc::SIGCHLD),
        )
        .expect("clone failed")
    }
}