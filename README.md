# Awl Flow

Awl Flow is a shell for Windows 11. It draws a frosted border around your screen. Search, your apps, quick controls, notifications, a performance panel, screenshots and screen recording live inside that border.

It is written in Rust and draws natively with DirectComposition, Direct2D and DirectWrite.

## Install

1. Download **Awl-Flow-Setup-<version>.exe** from the [latest release](https://github.com/JeremiahOladele/Awl-Flow/releases/latest).
2. Run it and choose **Install**. Awl Flow is installed for your user only. It doesn't need admin rights or a terminal, and it starts when setup is done.

Windows may say "Windows protected your PC" because the setup isn't signed with a code-signing certificate yet. Choose **More info → Run anyway**.

After installing:
- **Start menu:** Awl Flow is listed there.
- **Uninstall:** Settings → Apps → Installed apps → Awl Flow → Uninstall. Your settings stay in `%LOCALAPPDATA%\Awl-Flow`.
- **Start at sign-in:** the checkbox in setup, or later in search: `>Config` → "Start Awl when you sign in".
- **Updates:** in search, run `>Update Awl`. Awl Flow downloads the newest release, installs it and restarts. When Awl Flow starts at sign-in, it asks if a newer version is out. You can choose "Don't show again for this version".

### Notifications tab

To read your notifications, Windows needs Awl Flow to have a package identity. Until Awl Flow is signed, Windows only allows that with **Developer Mode** on (Settings → System → For developers). If it's off, everything works except the Notifications tab. Turn it on and run setup again to enable it.

## Requirements

- Windows 11 (x64)
- A Direct3D 11 graphics adapter

## Building from source

Requires Rust 1.88+ and the Windows 10/11 SDK (`rc.exe`).

```
cargo build --release -p awl          # target/release/Awl-Flow.exe
cargo build --release -p awl-setup    # target/release/Awl-Flow-Setup.exe (carries the exe above; build it second)
cargo test --workspace
```

The project's working rules are in `AGENTS.md`. Design notes and acceptance records are in `docs/`. The release process is in `docs/VERSIONING.md`.

Awl Flow is the Rust edition of Awl. The original WPF app is "Awl Classic".
