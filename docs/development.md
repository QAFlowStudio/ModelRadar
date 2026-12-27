# Development

## Desktop application

The Windows desktop application lives in `apps/desktop`. The selected stack is Tauri 2, React, TypeScript, Vite, and Rust.

### Prerequisites

- Windows 10 or 11 (64-bit)
- Node.js 22 or later
- Rust stable with the MSVC toolchain
- Microsoft C++ Build Tools
- Microsoft Edge WebView2 Runtime

Tauri prerequisites may change; consult the official Tauri 2 setup guide before preparing a new machine.

### Run in development

From the repository root:

```powershell
cd apps/desktop
npm install
npm run tauri -- dev
```

For a frontend-only preview:

```powershell
cd apps/desktop
npm run dev
```

The browser preview does not provide native Tauri IPC. The desktop shell currently exposes only the minimal `get_app_info` command.

### Build

```powershell
cd apps/desktop
npm install
npm run build
npm run tauri -- build --no-bundle
```

The current CI compiles the Windows desktop executable without producing an installer. Installer packaging and code signing are not part of the current foundation.

### Current implementation boundary

The repository currently contains the desktop shell, frontend build, Rust entry point, minimal IPC, and Windows CI. The model catalog, SQLite persistence, provider adapters, credential management, model calls, and Gateway are not yet implemented.

Do not place provider API keys in frontend code, committed environment files, SQLite, logs, or test fixtures. Provider calls and credential access must be implemented in Rust behind explicit user actions.
