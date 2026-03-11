# Mini_runtime

A minimal runtime for docker. This project is more about learning what namespaces and cgroups are, and how runc works.


TODO: keep working on cgroups, namespaces, seccompBPF, figure out priviledge stuff. Later integrate with docker.

### For quick testing:
```
sudo apt install busybox-static

mkdir -p rootfs/bin
mkdir -p rootfs/proc
cp /bin/busybox rootfs/bin
ln -s busybox rootfs/bin/sh
mkdir -p rootfs/etc
echo "root:x:0:0:root:/root:/bin/sh" > rootfs/etc/passwd

sudo ./target/debug/mini_runtime run ./rootfs /bin/sh

should get something like:
/ #: whoami
root
/ #: id
uid=0(root) gid=0 groups=0
/ #: hostname
your computer name
```