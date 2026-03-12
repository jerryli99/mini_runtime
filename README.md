# Mini_runtime

A minimal runtime for docker. This project is more about learning what namespaces and cgroups are, and how runc works.


TODO: keep working on cgroups, namespaces, seccompBPF, figure out priviledge stuff. Need to have more configuration options. 

### For quick testing:
```
Another test, using alpine's root file system instead of manually creating ours.
Will be improved later. But for now, we can have network connections! install stuff!

wget http://dl-cdn.alpinelinux.org/alpine/v3.19/releases/x86_64/alpine-minirootfs-3.19.1-x86_64.tar.gz
mkdir -p rootfs
tar xzf alpine-minirootfs-3.19.1-x86_64.tar.gz -C rootfs
sudo ./target/debug/mini_runtime run ./rootfs /bin/sh

# Inside the container (run these one by one)
/ # apk add shadow bash
/ # adduser -s /bin/bash jerry
# (enter password twice when prompted)

# Switch to jerry and set up the prompt
/ # su - jerry
~ $ echo 'export PS1="\u:\w\$ "' >> ~/.profile
~ $ echo 'export PS1="\u:\w\$ "' >> ~/.bashrc
~ $ exit

# Now test it
/ # su - jerry
jerry:~$ whoami
jerry
jerry:~$ 

```




#### (ignore)
```
This is old version: modify it if you know what you are doing, else, IGNORE. I just keep it here for future reference.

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

BUG: however, doing "ps" will have nothing to show since I did not mount /proc.
```