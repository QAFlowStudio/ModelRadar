# Development

## Desktop application

The Windows desktop application lives in apps/desktop.

### Prerequisites

- Windows 10 or 11 (64-bit)
- Node.js 22 or later
- Rust stable with the MSVC toolchain
- Microsoft C++ Build Tools
- Microsoft Edge WebView2 Runtime

Tauri prerequisites may change; consult the official Tauri 2 setup guide before preparing a new machine.

### Run in development

From the repository root:

~~~powershell
cd apps/desktop
npm install
npm run tauri -- dev
~~~

For a frontend-only preview:

~~~powershell
cd apps/desktop
npm run dev
~~~

The browser preview does not provide native Tauri IPC. The desktop shell exposes a small get_app_info command to verify the Rust-to-frontend bridge.

### Build

~~~powershell
cd apps/desktop
npm install
npm run build
npm run tauri -- build --no-bundle
~~~

The initial CI build compiles the Windows desktop executable without producing an installer. Installer packaging will be added after the first Windows build is verified.

## Current implementation boundary

This PR establishes the desktop shell, frontend build, Rust entry point, minimal IPC, and Windows CI. It does not yet implement the model catalog, provider configuration, credential storage, model calls, or Gateway.

Do not place provider API keys in frontend code, committed environment files, SQLite, logs, or test fixtures.
