# blog_os

A minimal 64-bit x86 operating system kernel written in Rust. It's at an early stage: for now it boots and prints `Hello World!` to the screen.

## Prerequisites

- [Git](https://git-scm.com/)
- [rustup](https://rustup.rs/), which installs `rustc` and `cargo`
- [QEMU](https://www.qemu.org/download/), to run the OS in a virtual machine
- A linker and build tools for your system, needed to install `bootimage`:
  - **Linux:** GCC (e.g. `sudo apt install build-essential`)
  - **macOS:** `xcode-select --install`
  - **Windows:** Visual Studio C++ Build Tools

### Installing QEMU

| System        | Command or step |
| ------------- | --------------- |
| Ubuntu/Debian | `sudo apt install qemu-system-x86` |
| Fedora        | `sudo dnf install qemu-system-x86` |
| Arch          | `sudo pacman -S qemu-system-x86` |
| macOS         | `brew install qemu` |
| Windows       | Use the installer from the QEMU website and add its folder to your `PATH` |

Check that it works:

```sh
qemu-system-x86_64 --version
```

## Setup

1. Install `bootimage`, which turns the kernel into a bootable disk image. Run this **before** entering the project folder:

   ```sh
   cargo install bootimage
   ```

2. Clone the repository:

   ```sh
   git clone https://github.com/argjendzuh/simpos.git
   cd simpos
   ```

3. Use the nightly Rust compiler for this project, since the build relies on unstable features:

   ```sh
   rustup override set nightly
   ```

4. Add the required components:

   ```sh
   rustup component add rust-src llvm-tools-preview
   ```

## Build and run

Build and boot the OS in QEMU:

```sh
cargo run
```

To only create the bootable disk image:

```sh
cargo bootimage
```

The image is written to `target/x86_64-simpos/debug/bootimage-simpos.bin`. You can also boot it manually:

```sh
qemu-system-x86_64 -drive format=raw,file=target/x86_64-simpos/debug/bootimage-simpos.bin
```

## Limitations

The OS only supports BIOS booting. It will not boot on UEFI-only machines.
