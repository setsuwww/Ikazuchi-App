# Ikazuchi Desktop

> Local-first code optimization desktop application built with Tauri 2, Rust, Vue 3, Vite, and Tailwind CSS.

## 1. Project Overview

**Ikazuchi Desktop** is a lightweight desktop application designed to optimize, simplify, manage, and compare local source-code files.

The application is built around a local-first and privacy-first philosophy. All file processing happens locally on the user's machine. No account, login, cloud database, or external processing server is required.

Ikazuchi is intended to help developers process code files efficiently through a desktop interface while using Rust for performance-intensive operations.

### Core Principles

- **Local-first:** Files are processed directly on the user's computer.
- **Privacy-first:** Source code is not uploaded to external servers.
- **Performance:** Rust handles parsing, optimization, and file processing.
- **Safety:** Original files are preserved by default.
- **Modularity:** Each feature has a clear separation between frontend, Tauri commands, and Rust engine.
- **Resource efficiency:** Avoid unnecessary memory allocations, duplicated processing, and expensive operations.
- **Offline-first:** Core functionality should work without an internet connection.

## 2. Technology Stack

### Desktop Runtime

| Technology | Purpose |
|---|---|
| Tauri 2 | Native desktop application runtime |
| Rust | Backend processing engine |
| Tauri Commands | Communication between Vue and Rust |
| Tauri Plugin Store | Persistent local application settings |
| Tauri Plugin Dialog | Native file and folder picker |
| Tauri Plugin FS | Filesystem integration |

### Frontend

| Technology | Purpose |
|---|---|
| Vue 3 | Frontend UI |
| JavaScript | Frontend application logic |
| Vite | Development server and build tool |
| Tailwind CSS 4 | Styling |
| Vue Router 4 | Frontend navigation |
| lucide-vue-next | Icons |

### Rust Processing Engine

| Crate | Purpose |
|---|---|
| serde | Serialization and deserialization |
| serde_json | JSON parsing and serialization |
| minify-html | HTML minification |
| lightningcss | CSS parsing and optimization |
| OXC | JavaScript and TypeScript parsing, minification, and code generation |
| vue-sfc | Vue Single File Component parsing |
| tree-sitter | Syntax-aware parsing infrastructure |
| tree-sitter-astro-next | Astro syntax parsing |
| tree-sitter-svelte-ng | Svelte syntax parsing |
| tempfile | Safe temporary files and atomic file writing |

Other dependencies may be introduced when necessary, provided they serve a clear purpose and do not unnecessarily increase application complexity.

## 3. Application Architecture

Ikazuchi uses a layered architecture:

```text
┌─────────────────────────────────────────────┐
│                 Vue 3 Frontend               │
│                                             │
│  Dashboard / Optimizer / File Manager       │
│  History / Settings                        │
└──────────────────────┬──────────────────────┘
                       │
                       │ Tauri invoke()
                       ▼
┌─────────────────────────────────────────────┐
│                Tauri 2 Runtime               │
│                                             │
│  Registered Commands                       │
│  Events / State / Native Plugins            │
└──────────────────────┬──────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────┐
│                 Rust Backend                │
│                                             │
│  Commands Layer                             │
│  ├── System                                 │
│  ├── Files                                  │
│  └── Optimizer                              │
│                                             │
│  Engine Layer                               │
│  ├── File Reader / Writer                   │
│  ├── Validation                             │
│  ├── Optimization Engine                    │
│  ├── Batch Processing                       │
│  └── Comparison / Simplification            │
└──────────────────────┬──────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────┐
│              Local Filesystem               │
│                                             │
│  Source Files / Output Files / Backups      │
│  Local Settings / Application Data          │
└─────────────────────────────────────────────┘
```
