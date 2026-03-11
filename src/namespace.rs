use nix::sched::{clone, CloneFlags};
use nix::sys::wait::waitpid;
use nix::unistd::Pid;

const STACK_SIZE: usize = 1024 * 1024;

pub fn spawn_namespaced<F>(func: F) -> Pid
where
    F: FnOnce() + Send + 'static,
{
    let mut stack: Vec<u8> = vec![0; STACK_SIZE];

    let mut func_option = Some(func);

    let cb = Box::new(move || -> isize {
        if let Some(f) = func_option.take() {
            f();
        }
        0
    });

    let child_pid = unsafe {
        clone(
            cb,
            &mut stack,
            CloneFlags::CLONE_NEWPID
                | CloneFlags::CLONE_NEWUTS
                | CloneFlags::CLONE_NEWNS,
            Some(libc::SIGCHLD),
        )
        .expect("clone failed")
    };

    waitpid(child_pid, None).expect("waitpid failed");

    child_pid
}
