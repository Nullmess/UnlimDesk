<p align="center">
    <img src="assets/app-icon.png" width="160" alt="UnlimDesk">
</p>

<h1 align="center">
    <strong>UnlimDesk</strong>
</h1>

---

<p align="center">
    ☁️ Unlim Cloud desktop client powered by Telegram storage.
</p>

<p align="center">
    <a href="https://github.com/Nullmess/UnlimDesk/stargazers">
        <img src="https://img.shields.io/github/stars/Nullmess/UnlimDesk?style=flat&logo=github" alt="Stars">
    </a>
    <a href="https://github.com/nullmess/UnlimDesk/releases/latest">
        <img src="https://img.shields.io/github/v/release/nullmess/UnlimDesk?style=flat&label=release" alt="Release">
    </a>
    <a href="LICENSE">
        <img src="https://img.shields.io/github/license/Nullmess/UnlimDesk?style=flat" alt="License">
    </a>
    <img src="https://hits.sh/github.com/Nullmess/UnlimDesk.svg?label=views" alt="Views">
</p>

<p align="center">
    <img src="assets/desktop.png" alt="UnlimDesk preview" width="900">
</p>

---

## ✨ Features

- Desktop interface for Unlim Cloud
- Native application experience powered by Tauri and Rust
- Dedicated window independent from the browser
- Windows, Linux and macOS builds
- Integrated session logout
- Upload activity indicator
- Simplified Unlim Cloud interface for desktop use
- External links automatically opened in the system browser
- Lightweight open-source desktop wrapper

---

## 🚀 Usage

To use this project, follow the steps below from the project directory.

### 1️⃣ Install dependencies

Install the [Rust toolchain](https://rustup.rs/):

```shell
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Linux, install the WebKitGTK development packages required by Tauri. See the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

Run UnlimDesk:

```shell
cargo run
```

### 2️⃣ Build the application

The build must be run on the target operating system. Each platform produces its own folder in `build/`.

#### Windows

```shell
./src/package.sh
```

The generated application is written to: `build/UnlimDesk-windows-x64/`

#### Linux

```shell
./src/package.sh
```

The generated application is written to: `build/UnlimDesk-linux-x64/`

#### macOS

```shell
./src/package.sh
```

The generated application is written to: `build/UnlimDesk-macos-x64/`

#### Clean

```shell
cargo clean
```

---

## ⚖️ Disclaimer

UnlimDesk is an unofficial open-source desktop client for [Unlim Cloud](https://unlim-cloud.web.app/), originally created by [inulute](https://github.com/inulute). This project is independent and is not affiliated with or endorsed by the original Unlim Cloud project.

---

## 👤 Author

Give a ⭐️ if UnlimDesk helped you!

---

## 📄 License

Copyright © 2025-2026 [Nullmess](https://github.com/Nullmess).<br /> This project is licensed under the [MIT License](LICENSE).
