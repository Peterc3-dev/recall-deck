use crate::card::{Card, Deck};

pub fn deck() -> Deck {
    Deck {
        id: "linux-cachyos".into(),
        name: "Linux / CachyOS".into(),
        description: "sysfs, procfs, systemd, kernel modules, cgroups, and Linux administration."
            .into(),
        cards: vec![
            Card {
                id: "linux-procfs".into(),
                front: "What is /proc (procfs) and what information does it expose?".into(),
                back: "A virtual filesystem providing process and kernel information. /proc/[pid]/ has per-process data (maps, status, fd, cmdline). /proc/cpuinfo, /proc/meminfo, /proc/interrupts expose hardware/kernel state. Files are generated on read, not stored on disk.".into(),
                code: Some("cat /proc/self/status  # current process info\ncat /proc/meminfo      # memory statistics\nls /proc/1/fd/         # file descriptors of PID 1".into()),
                tags: vec!["filesystem".into(), "debugging".into()],
            },
            Card {
                id: "linux-sysfs".into(),
                front: "What is /sys (sysfs) and how does it differ from /proc?".into(),
                back: "/sys exposes the kernel's device model: buses, drivers, devices, classes. Structured hierarchy (unlike /proc's flat namespace). Writable for configuration (e.g., GPU power state, brightness). One value per file (unlike /proc's multi-line formats).".into(),
                code: Some("# GPU memory info\ncat /sys/class/drm/card1/device/mem_info_vram_total\n# CPU frequency\ncat /sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq".into()),
                tags: vec!["filesystem".into(), "hardware".into()],
            },
            Card {
                id: "linux-systemd-units".into(),
                front: "What are the main systemd unit types?".into(),
                back: "service: daemons/processes. socket: IPC/network socket activation. timer: scheduled tasks (cron replacement). mount/automount: filesystem mounts. target: grouping (like runlevels). path: filesystem path monitoring. slice: cgroup resource control.".into(),
                code: Some("systemctl status sshd.service\nsystemctl list-timers\nsystemctl list-units --type=socket".into()),
                tags: vec!["systemd".into()],
            },
            Card {
                id: "linux-systemd-lifecycle".into(),
                front: "Describe the systemd service lifecycle.".into(),
                back: "States: inactive -> activating -> active (running/exited) -> deactivating -> inactive/failed. Key directives: ExecStart, ExecStop, Restart=on-failure, WantedBy (for enable). Type: simple (default), forking, oneshot, notify, dbus.".into(),
                code: Some("[Unit]\nDescription=My Service\nAfter=network.target\n\n[Service]\nType=simple\nExecStart=/usr/bin/myapp\nRestart=on-failure\n\n[Install]\nWantedBy=multi-user.target".into()),
                tags: vec!["systemd".into()],
            },
            Card {
                id: "linux-kernel-modules".into(),
                front: "How do Linux kernel modules work?".into(),
                back: "Loadable code that extends the kernel at runtime without reboot. insmod/modprobe load, rmmod unloads, lsmod lists. modprobe handles dependencies. Module parameters via /sys/module/[name]/parameters/. Config: /etc/modprobe.d/, /etc/modules-load.d/.".into(),
                code: Some("lsmod | grep amdgpu\nmodprobe amdxdna          # load with dependencies\nmodinfo amdgpu            # module info\ncat /etc/modules-load.d/amdxdna.conf".into()),
                tags: vec!["kernel".into()],
            },
            Card {
                id: "linux-cgroups".into(),
                front: "What are cgroups (control groups)?".into(),
                back: "Kernel feature to limit, account, and isolate resource usage (CPU, memory, I/O, network) for groups of processes. v2 (unified hierarchy) is current. systemd uses cgroups for service resource management. Basis of container isolation (Docker, podman).".into(),
                code: Some("# View current cgroup hierarchy\nsystemd-cgls\n# Resource limits for a service\nsystemctl set-property myservice.service MemoryMax=512M\n# Direct cgroup v2\ncat /sys/fs/cgroup/user.slice/memory.max".into()),
                tags: vec!["kernel".into(), "containers".into()],
            },
            Card {
                id: "linux-namespaces".into(),
                front: "What are Linux namespaces?".into(),
                back: "Kernel feature that isolates system resources per process group. Types: PID (process IDs), NET (network stack), MNT (mount points), UTS (hostname), IPC (IPC resources), USER (UID/GID mapping), CGROUP. Foundation of containers alongside cgroups.".into(),
                code: Some("# Run command in new namespaces\nunshare --pid --fork --mount-proc bash\n# List namespaces of a process\nls -la /proc/self/ns/".into()),
                tags: vec!["kernel".into(), "containers".into()],
            },
            Card {
                id: "linux-udev".into(),
                front: "What is udev and how do udev rules work?".into(),
                back: "udev is the device manager for the Linux kernel. When hardware events occur, the kernel sends uevents; udevd processes them using rules in /etc/udev/rules.d/ and /usr/lib/udev/rules.d/. Rules can: set permissions, create symlinks, run scripts, set environment variables.".into(),
                code: Some("# /etc/udev/rules.d/99-amdxdna.rules\nSUBSYSTEM==\"accel\", KERNEL==\"accel*\", GROUP=\"render\", MODE=\"0660\"\n# Reload rules\nsudo udevadm control --reload-rules\nsudo udevadm trigger".into()),
                tags: vec!["hardware".into(), "kernel".into()],
            },
            Card {
                id: "linux-journalctl".into(),
                front: "How do you use journalctl effectively?".into(),
                back: "journalctl reads the systemd journal. Key flags: -u (unit), -f (follow), -b (current boot), -p err (priority filter), --since/--until (time range), -k (kernel messages), --no-pager, -o json (output format). Persistent logging requires /var/log/journal/ directory.".into(),
                code: Some("journalctl -u sshd -b --since '1 hour ago'\njournalctl -p err -b    # errors this boot\njournalctl -k           # kernel messages (like dmesg)\njournalctl --disk-usage # check journal size".into()),
                tags: vec!["systemd".into(), "debugging".into()],
            },
            Card {
                id: "linux-pacman".into(),
                front: "What are the key pacman commands (Arch/CachyOS)?".into(),
                back: "pacman -Syu: full system upgrade. -S pkg: install. -R pkg: remove. -Rs: remove with unused deps. -Ss: search repos. -Qs: search installed. -Qi: package info. -Ql: list files. -Qo /path: which package owns file. CachyOS adds cachyos repos with optimized packages.".into(),
                code: Some("pacman -Syu                  # sync + upgrade\npacman -S --needed base-devel # install if not present\npacman -Qs linux              # search installed\nparu -S aur-package           # AUR helper".into()),
                tags: vec!["package-management".into()],
            },
            Card {
                id: "linux-file-permissions".into(),
                front: "Explain Linux file permissions (rwx, setuid, setgid, sticky).".into(),
                back: "rwx for user/group/other (octal 0-7). setuid (4xxx): execute as file owner. setgid (2xxx): execute as file group / new files inherit directory group. Sticky bit (1xxx): only owner can delete files in directory (used on /tmp). ACLs provide finer control.".into(),
                code: Some("chmod 755 script.sh      # rwxr-xr-x\nchmod u+s /usr/bin/prog  # setuid\nchmod g+s /shared/dir    # setgid\nchmod +t /tmp            # sticky bit\ngetfacl file.txt         # view ACLs".into()),
                tags: vec!["filesystem".into(), "security".into()],
            },
            Card {
                id: "linux-dmesg".into(),
                front: "What is dmesg and when do you use it?".into(),
                back: "dmesg reads the kernel ring buffer — messages from the kernel and drivers. Essential for: hardware detection, driver issues, boot problems, USB events, disk errors. Use dmesg -w to follow live. Same data as journalctl -k but available without systemd.".into(),
                code: Some("dmesg | tail -20          # recent kernel messages\ndmesg -w                  # follow live\ndmesg -T                  # human-readable timestamps\ndmesg | grep -i error     # find errors".into()),
                tags: vec!["debugging".into(), "kernel".into()],
            },
            Card {
                id: "linux-strace".into(),
                front: "What is strace and how do you use it?".into(),
                back: "strace traces system calls and signals of a process. Shows every kernel interaction: file opens, reads, writes, memory maps, network calls. Invaluable for debugging 'why does this program fail'. -f follows forks, -e filters syscall types, -c gives summary statistics.".into(),
                code: Some("strace -f -e trace=file ls /tmp  # file-related syscalls\nstrace -c program               # syscall summary\nstrace -p 1234                   # attach to running process\nstrace -e trace=network curl ... # network calls only".into()),
                tags: vec!["debugging".into()],
            },
            Card {
                id: "linux-ip-command".into(),
                front: "What replaced ifconfig and how do you use the ip command?".into(),
                back: "The `ip` command (iproute2) replaces ifconfig, route, arp, netstat. Subcommands: ip addr (addresses), ip link (interfaces), ip route (routing), ip neigh (ARP/NDP). ss replaces netstat for socket stats.".into(),
                code: Some("ip addr show              # all interfaces + addresses\nip link set wlan0 up     # bring interface up\nip route show            # routing table\nss -tlnp                 # listening TCP sockets".into()),
                tags: vec!["networking".into()],
            },
            Card {
                id: "linux-tmpfiles".into(),
                front: "What is systemd-tmpfiles?".into(),
                back: "Manages creation, deletion, and cleanup of temporary and volatile files. Config in /etc/tmpfiles.d/ and /usr/lib/tmpfiles.d/. Types: d (create dir), f (create file), r (remove), z (set permissions). Runs at boot and periodically via systemd-tmpfiles-clean.timer.".into(),
                code: Some("# /etc/tmpfiles.d/myapp.conf\nd /run/myapp 0755 myuser mygroup -\nf /tmp/myapp.pid 0644 root root -\n# Apply manually\nsystemd-tmpfiles --create".into()),
                tags: vec!["systemd".into(), "filesystem".into()],
            },
            Card {
                id: "linux-perf".into(),
                front: "What is the perf tool used for?".into(),
                back: "Linux performance profiling using hardware performance counters. perf stat: event counts. perf record + perf report: sampling profiler. perf top: live function hotspots. Can profile: CPU cycles, cache misses, branch mispredictions, context switches, page faults.".into(),
                code: Some("perf stat ./my_program           # event summary\nperf record -g ./my_program      # sample with call graphs\nperf report                       # analyze samples\nperf top                          # live system profile".into()),
                tags: vec!["performance".into(), "debugging".into()],
            },
        ],
    }
}
