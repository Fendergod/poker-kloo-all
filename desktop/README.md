# Poker KLOO ALL — Windows EXE

This is a Rust desktop shell for the existing Poker KLOO ALL web application.
The game files are embedded into the release executable and served from a
loopback HTTP address so browser features such as service workers can use a
normal local origin.

## Build

On Windows with the stable Rust toolchain installed:

```powershell
cargo build --release
```

The executable is written to `target/release/poker-kloo-all.exe`.

The application uses the Microsoft Edge WebView2 runtime supplied by Windows
or installed separately on systems where it is missing.
