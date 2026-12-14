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

### Responsibilities

**Vue 3**
- Displays the application interface.
- Handles navigation and user interactions.
- Collects processing options.
- Displays optimization results and progress.
- Manages frontend state.
- Calls registered Tauri commands.

**Tauri 2**
- Bridges frontend and Rust.
- Registers backend commands.
- Provides native dialogs and local application integrations.
- Handles backend event communication.

**Rust**
- Validates input paths and file metadata.
- Reads and writes local files.
- Parses and optimizes source code.
- Executes batch processing.
- Handles cancellation and progress reporting.
- Produces structured processing results.

**Filesystem**
- Stores original source files.
- Stores generated output files.
- Stores optional backups.
- Stores local application settings.

## 4. Main Application Modules

The application navigation consists of:

```text
WORKSPACE
├── Overview
├── Optimizer
└── File Manager

ACTIVITY
└── History

SETTINGS
└── Settings
```

### 4.1 Overview

The Overview page acts as the application's main dashboard.

It should provide a quick summary of application activity, such as:

- Total processed files.
- Successful optimizations.
- Total saved bytes.
- Recent processing activity.
- Quick access to Optimizer and File Manager.

Dashboard statistics should be based on actual locally available processing data. Do not display fabricated statistics.

### 4.2 Optimizer

Optimizer is the primary feature of Ikazuchi.

It allows users to optimize supported source-code files individually or in batches.

Supported extensions:

| Format | Extensions |
|---|---|
| HTML | `.html`, `.htm` |
| CSS | `.css` |
| JavaScript | `.js`, `.mjs`, `.cjs` |
| JSON | `.json` |
| TypeScript | `.ts` |
| JSX | `.jsx` |
| TSX | `.tsx` |
| Vue | `.vue` |
| Astro | `.astro` |
| Svelte | `.svelte` |

The optimizer should eventually contain three distinct capabilities:

#### A. Minify

Minify reduces unnecessary code size while preserving program behavior.

Examples:
- Removing unnecessary whitespace.
- Removing optional syntax where safe.
- Compressing JavaScript.
- Optimizing CSS declarations.
- Compacting JSON.
- Reducing HTML markup size.
- Optimizing supported script and style sections in framework files.

Minify options should be configurable.

Potential options:
- Compression.
- Identifier mangling.
- Comment preservation.
- Minification level or preset.
- Framework-specific processing options.

Important: Unsupported syntax or unsafe transformations must produce a clear error rather than silently corrupting the source.

#### B. Simplify

Simplify is a separate operation from Minify.

Its purpose is to make code simpler through conservative, syntax-aware transformations.

Possible transformations:
- Remove redundant expressions when equivalence is guaranteed.
- Simplify safe boolean expressions.
- Remove unreachable code when proven safe.
- Normalize redundant syntax.
- Apply safe AST-level transformations.

Simplify must not be implemented as another name for Minify.

It must preserve program behavior and avoid transformations that depend on assumptions about runtime values, environment variables, side effects, or application-specific behavior.

If a transformation cannot be proven safe, leave the original code unchanged.

#### C. Code Comparing

Code Comparing allows users to compare two source-code inputs.

Possible comparison modes:

- Original versus optimized output.
- Original file versus modified file.
- Two manually selected local files.
- Before versus after Simplify.

The comparison engine should produce structured results containing:

- Added lines.
- Removed lines.
- Unchanged lines.
- Line numbers.
- Change statistics.
- Similarity or difference metrics, if reliably calculated.

The frontend should display a readable side-by-side or unified diff.

Comparison must not modify either source file.

### 4.3 File Manager

File Manager handles local file operations.

Its responsibilities include:

- Selecting a single file.
- Selecting multiple files.
- Selecting folders.
- Reading supported text files.
- Displaying file metadata.
- Choosing output destinations.
- Writing generated files.
- Creating backups.
- Handling overwrite confirmation.

The File Manager should use native Tauri dialogs rather than relying on browser-only file input behavior.

Supported file selection is centralized in:

```text
src/lib/tauri/file-picker.js
```

Filesystem operations are exposed through Rust commands where appropriate.

### 4.4 History

History provides a record of previous processing activities.

Potential information:

- Source filename.
- Output filename.
- Processing type.
- Processing date.
- Original file size.
- Output file size.
- Saved bytes.
- Saved percentage.
- Processing status.

History should be stored locally.

Do not introduce a cloud database just to support this feature.

### 4.5 Settings

Settings are persisted locally using Tauri Plugin Store.

Current default configuration:

```javascript
{
  appearance: {
    theme: "light",
    accentColor: "violet"
  },
  editor: {
    fontSize: 14,
    tabSize: 2,
    wordWrap: true,
    minimap: false
  },
  processing: {
    preserveOriginal: true,
    createBackup: true,
    maxFileSize: 50
  }
}
```

Settings should support:

- Appearance preferences.
- Editor preferences.
- File processing preferences.
- Maximum file size.
- Original-file preservation.
- Automatic backup behavior.
- Reset to defaults.

The settings implementation must preserve default values when individual settings are missing.

## 5. Main Processing Flows

### 5.1 Single File Optimization

```text
User opens Optimizer
        |
        ▼
Select source file
        |
        ▼
Vue receives local file path
        |
        ▼
User selects operation and options
        |
        ▼
Vue invokes Rust command
        |
        ▼
Rust validates file path
        |
        ▼
Rust reads file
        |
        ▼
Rust detects file extension
        |
        ▼
Optimization engine processes source
        |
        ▼
Rust generates OptimizationResult
        |
        ▼
Vue displays preview and statistics
        |
        ▼
User selects output destination
        |
        ▼
Rust writes output atomically
        |
        ▼
Vue displays success or error
```

The application should not automatically overwrite the original source file.

### 5.2 Batch Optimization

```text
User selects multiple files
        |
        ▼
User selects output directory
        |
        ▼
Vue creates unique batch ID
        |
        ▼
Vue invokes start_batch_optimization
        |
        ▼
Rust registers cancellation state
        |
        ▼
Rust processes files sequentially
        |
        ├── Validate source
        ├── Read source
        ├── Optimize source
        ├── Generate unique output path
        └── Write output
        |
        ▼
Rust emits progress events
        |
        ▼
Vue updates progress interface
        |
        ▼
Batch completes or is cancelled
        |
        ▼
Vue displays final summary
```

Batch processing must support:

- Per-file success and failure.
- Duplicate source detection.
- Duplicate output filename handling.
- Cancellation.
- Progress reporting.
- Independent error reporting.
- Final processing statistics.

One failed file should not automatically invalidate every other file in the batch.

### 5.3 File Manager Write Flow

```text
User selects source file
        |
        ▼
User chooses output destination
        |
        ▼
Check preserveOriginal setting
        |
        ▼
Check whether output already exists
        |
        ▼
If overwrite is required:
Ask for explicit confirmation
        |
        ▼
If backup is enabled:
Validate backup destination
        |
        ▼
Create backup before overwrite
        |
        ▼
Write output through Rust
        |
        ▼
Return write metadata
        |
        ▼
Display result
```

### 5.4 Code Comparing

```text
User opens Code Comparing
        |
        ▼
Select left/source input
        |
        ▼
Select right/target input
        |
        ▼
Rust receives both inputs
        |
        ▼
Validate comparison inputs
        |
        ▼
Run diff algorithm
        |
        ▼
Generate structured diff result
        |
        ▼
Return result to Vue
        |
        ▼
Display unified or side-by-side diff
```

Neither input should be modified.

## 6. Rust Backend Structure

The following is the agreed Rust architecture.

```text
src-tauri/
├── Cargo.toml
├── Cargo.lock
├── build.rs
├── tauri.conf.json
├── capabilities/
│   └── default.json
│
└── src/
    ├── main.rs
    ├── lib.rs
    │
    ├── commands/
    │   ├── mod.rs
    │   ├── system.rs
    │   ├── files.rs
    │   └── optimizer.rs
    │
    └── engine/
        ├── mod.rs
        ├── error.rs
        ├── validation.rs
        ├── file_reader.rs
        ├── file_writer.rs
        ├── batch_optimizer.rs
        │
        └── optimizer/
            ├── mod.rs
            ├── result.rs
            ├── html.rs
            ├── css.rs
            ├── javascript.rs
            ├── json.rs
            ├── vue.rs
            ├── astro.rs
            └── svelte.rs
```

Additional modules may be introduced for Simplify and Code Comparing when their implementations are developed. They should be placed in the appropriate engine or command layer without unnecessarily restructuring existing modules.

### 6.1 Commands Layer

The commands layer exposes Rust functionality to Vue through Tauri.

#### `commands/system.rs`

Responsible for:
- Application information.
- System information when required.
- Basic runtime-related commands.

#### `commands/files.rs`

Responsible for:
- Reading local text files.
- Writing local text files.
- Returning file metadata.
- Exposing safe filesystem operations.

#### `commands/optimizer.rs`

Responsible for:
- Single-file optimization.
- Batch optimization.
- Batch cancellation.
- Progress events.
- Simplify command integration.
- Code comparison command integration.

The commands layer should remain thin.

Heavy processing belongs in `engine/`, not directly inside Tauri command handlers.

### 6.2 Engine Layer

#### `engine/error.rs`

Centralized application error representation.

Current structure:

```rust
use serde::Serialize;
use std::fmt;

#[derive(Debug, Serialize)]
pub struct AppError {
    pub code: String,
    pub message: String,
}
```

Errors should contain:
- Stable error codes.
- Human-readable messages.
- Useful context without exposing sensitive source contents.

#### `engine/validation.rs`

Responsible for:
- Empty path validation.
- Filename validation.
- Extension validation.
- File existence.
- Regular file validation.
- Maximum file size.
- Input metadata.

#### `engine/file_reader.rs`

Responsible for:
- Reading supported local text files.
- UTF-8 validation.
- File size checks.
- Returning file contents and metadata.

#### `engine/file_writer.rs`

Responsible for:
- Writing local output files.
- Overwrite protection.
- Temporary file creation.
- Atomic replacement.
- File synchronization.
- Safe error reporting.

The writer should not silently overwrite an existing file without explicit permission.

#### `engine/batch_optimizer.rs`

Responsible for:
- Batch input validation.
- Duplicate source detection.
- Output filename generation.
- Per-file optimization.
- Per-file error handling.
- Progress callbacks.
- Cancellation checks.
- Final batch statistics.

#### `engine/optimizer/`

Contains format-specific optimization implementations.

Each format-specific module should expose a clear processing interface and return useful errors.

The main `optimizer/mod.rs` acts as the format router.

## 7. Frontend Project Structure

The frontend uses Vue 3, JavaScript, Vite, Vue Router, and Tailwind CSS.

The following is the intended frontend organization based on the existing application architecture. Preserve existing filenames and component locations when integrating it into the actual repository.

```text
src/
├── main.js
├── App.vue
├── main.css
│
├── assets/
│
├── components/
│   ├── layout/
│   │   ├── AppSidebar.vue
│   │   ├── AppHeader.vue
│   │   └── AppLayout.vue
│   │
│   ├── optimizer/
│   │   ├── OptimizerPanel.vue
│   │   ├── FileSelector.vue
│   │   ├── OptimizationOptions.vue
│   │   ├── OptimizationResult.vue
│   │   ├── BatchProgress.vue
│   │   └── CodePreview.vue
│   │
│   ├── file-manager/
│   │   ├── FileDetails.vue
│   │   ├── FileActions.vue
│   │   └── WriteConfirmation.vue
│   │
│   └── shared/
│       ├── AppButton.vue
│       ├── AppCard.vue
│       ├── AppDialog.vue
│       └── AppEmptyState.vue
│
├── pages/
│   ├── OverviewPage.vue
│   ├── OptimizerPage.vue
│   ├── FilesPage.vue
│   ├── HistoryPage.vue
│   └── SettingsPage.vue
│
├── router/
│   └── index.js
│
├── lib/
│   └── tauri/
│       ├── store.js
│       ├── file-picker.js
│       ├── filesystem.js
│       └── optimizer.js
│
├── composables/
│   ├── useSettings.js
│   ├── useOptimizer.js
│   └── useBatchOptimizer.js
│
└── utils/
    ├── format.js
    ├── file.js
    └── errors.js
```

This is an architectural reference, not permission to blindly create duplicate files. Before implementation, inspect the repository and reuse existing components and utilities.

### 7.1 Frontend Responsibilities

**Pages**
- Represent individual application screens.
- Coordinate page-level interactions.
- Avoid embedding large backend-processing logic.

**Components**
- Reusable interface elements.
- Feature-specific UI.
- Presentation and interaction.

**Composables**
- Reusable Vue state and behavior.
- Processing state.
- Batch progress state.
- Settings state.

**Tauri Utilities**
- Centralized Tauri command invocation.
- File picker operations.
- Local store operations.
- Filesystem integration.

**Utils**
- Formatting.
- File extension handling.
- Error presentation.
- Shared frontend helpers.

## 8. Tauri Integration

Frontend communicates with Rust using Tauri's `invoke()` API.

Correct import:

```javascript
import { invoke } from "@tauri-apps/api/core";
```

Example:

```javascript
const result = await invoke("optimize_local_file", {
  path: selectedPath,
  maxSizeMb: 50
});
```

Tauri command argument names should follow the serialized command argument convention. Check frontend payload keys against the actual Rust function signatures.

### Batch Progress Events

Rust emits:

```text
batch-optimization-progress
```

Vue listens using Tauri's event API.

The event contains information such as:

- `batchId`
- `total`
- `completed`
- `succeeded`
- `failed`
- `cancelled`
- `sourcePath`
- `status`
- `outputPath`
- `error`

The frontend should filter events by the active batch ID when multiple batches or stale events are possible.

## 9. File Safety and Data Integrity

File safety is a critical part of Ikazuchi.

### Original File Preservation

Default behavior:

```javascript
preserveOriginal: true
```

The application must preserve original files unless the user explicitly chooses otherwise.

### Backup

Default behavior:

```javascript
createBackup: true
```

When overwriting is enabled and backups are requested:
1. Validate source path.
2. Validate output path.
3. Validate backup path.
4. Ensure paths do not conflict.
5. Create the backup.
6. Perform the write.

### Atomic Writing

Rust should use temporary files in the target directory and atomically commit the output where supported.

This reduces the risk of leaving partially written output files.

### Path Validation

Rust must validate paths independently.

Frontend validation is useful for user experience, but it is not a security boundary.

### Symbolic Links

Direct writing to symbolic-link targets should be rejected unless a carefully designed policy explicitly supports them.

### Logging

Never log complete source-code contents.

Avoid exposing sensitive local file paths unnecessarily.

## 10. Performance Strategy

Ikazuchi should remain lightweight.

Guidelines:

- Use `spawn_blocking` for CPU-intensive or blocking filesystem operations.
- Avoid blocking the Tauri async runtime.
- Avoid unnecessary `String` cloning.
- Avoid loading the same source file multiple times.
- Use buffered IO when it benefits the processing algorithm.
- Prefer syntax-aware parsing over fragile regex-based transformations.
- Use parallel batch processing only after measuring performance and memory usage.
- Keep progress events reasonably lightweight.
- Respect cancellation requests between processing stages.
- Avoid unnecessary dependencies.

Do not optimize for theoretical performance at the cost of code safety or maintainability.

## 11. UI and Design Guidelines

Ikazuchi uses a clean, modern, restrained desktop interface.

### Visual Direction

- Light theme by default.
- Neutral gray application background.
- White sidebar and header.
- Subtle 1px borders.
- Violet as the primary accent color.
- Lucide icons.
- Clear typography.
- Consistent spacing.
- Minimal visual decoration.

### Avoid

- Excessive gradients.
- Glassmorphism.
- Heavy shadows.
- Glowing elements.
- Unnecessary hover scaling.
- Excessively rounded components.
- Overly decorative dashboards.
- Generic AI-generated dashboard aesthetics.

The UI should feel like a polished developer tool, not a landing page.

### Layout Dimensions

Current layout direction:

- Sidebar width: approximately 248px.
- Header height: approximately 64px.
- Sidebar: white with a subtle right border.
- Header: white with a subtle bottom border.
- Main content: light gray background.

## 12. Current Development State

The following reflects the last confirmed development state, not a claim that every feature is production-ready.

### Completed and Tested

- Tauri 2 project setup.
- Vue 3 and Vite integration.
- Tailwind CSS 4 integration.
- Vue Router integration.
- Tauri Store integration.
- Persistent local settings.
- Native file picker.
- Multi-file picker.
- Folder picker.
- Save location picker.
- Local text-file reading.
- Local text-file writing.
- Backup and overwrite safety in the frontend flow.
- Rust file validation.
- Rust file reader.
- Atomic Rust file writer.
- HTML optimization engine.
- CSS optimization engine.
- JavaScript optimization engine.
- JSON optimization engine.
- Vue SFC optimization engine.
- Astro optimization engine.
- Svelte optimization engine.
- Initial batch optimization.
- Unique output filename handling.
- Batch progress events.
- Batch cancellation infrastructure.
- JavaScript optimization options.
- CSS optimization options.

### Previously Confirmed Tests

The Rust test suite previously reported:

```text
49 passed
0 failed
```

The file writer tests included:

- Writing a new file.
- Rejecting an existing file without overwrite permission.
- Atomically replacing an existing file.
- Rejecting a missing output directory.

Batch tests included:

- Rejecting an output directory identical to the source directory.
- Rejecting duplicate source files.
- Generating unique output names for duplicate filenames.

Manual batch testing also confirmed successful processing of HTML, CSS, and JavaScript files.

These are historical confirmations. Always run the current test suite before claiming the latest repository state passes.

### Not Yet Confirmed as Complete

- Full Minify option integration across all formats.
- Simplify implementation.
- Code Comparing implementation.
- Full integration testing.
- Production-grade batch error and cancellation testing.
- Performance benchmarks.
- Complete history persistence and reporting.

## 13. Development Commands

Run the desktop application:

```bash
npm run tauri dev
```

Frontend-only development server:

```bash
npm run dev
```

Rust formatting:

```bash
cd src-tauri
cargo fmt
```

Rust compilation check:

```bash
cargo check
```

Rust tests:

```bash
cargo test
```

Frontend production build:

```bash
npm run build
```

Use the Tauri runtime when testing native filesystem APIs, native dialogs, and Tauri commands. Running only the Vite development server does not provide the full native desktop environment.

## 14. Rust Development Rules

Any AI or developer working on Ikazuchi must follow these rules:

1. Preserve the agreed folder structure unless there is a clear architectural reason to change it.
2. Do not rename existing modules casually.
3. Keep commands thin and move processing logic into the engine.
4. Do not put heavy processing inside Vue components.
5. Do not replace Rust processing with frontend-only JavaScript implementations.
6. Do not use regex as a substitute for a proper parser when syntax-aware processing is required.
7. Preserve original files by default.
8. Never silently overwrite existing output.
9. Return structured errors with stable error codes.
10. Add tests for new engine behavior.
11. Keep existing tests passing.
12. Do not remove working functionality to make a new feature easier.
13. Avoid unnecessary dependencies.
14. Preserve existing Cargo release profile configuration.
15. Do not introduce cloud services, authentication, or remote processing.
16. Verify Tauri command registration whenever a new command is added.
17. Ensure frontend argument names match Rust command signatures.
18. Do not claim a feature is complete until it is integrated and tested.

## 15. Instructions for AI Coding Agents

You are working on an existing project called **Ikazuchi Desktop**.

Your job is to continue the existing implementation, not redesign the entire application or replace its architecture.

Before modifying code:

1. Inspect the existing repository structure.
2. Read the relevant Rust modules.
3. Read `Cargo.toml` and preserve existing dependencies unless changes are justified.
4. Inspect `lib.rs` to understand command registration.
5. Inspect the existing Vue frontend before introducing new components.
6. Understand existing command payloads and return structures.
7. Identify dependencies between modules before editing.

When implementing a feature:

- Provide complete file replacements when multiple changes are related.
- Include exact file paths.
- Include every required import and module declaration.
- Update Tauri command registration when needed.
- Add or update tests.
- Avoid incomplete placeholder implementations.
- Do not invent functions or assume APIs exist.
- Do not create duplicate components or modules.
- Do not ask the user to resend files that are already available in the repository.
- Do not stop after describing a plan. Implement the requested functionality.

After implementation, verify:

```bash
cargo fmt
cargo check
cargo test
npm run build
```

If a command fails, fix the actual cause rather than hiding or suppressing the error.

### Primary Development Objective

Complete the three core Optimizer capabilities:

1. **Minify** — configurable, syntax-aware optimization across supported formats.
2. **Simplify** — safe code simplification, separate from minification.
3. **Code Comparing** — reliable structured diff between two code inputs.

Then integrate them into the existing Vue frontend and Tauri command architecture without breaking File Manager, Settings, or Batch Processing.

---

**Project Identity:** Ikazuchi Desktop  
**Application Type:** Local-first desktop developer tool  
**Backend:** Rust  
**Desktop Runtime:** Tauri 2  
**Frontend:** Vue 3 + JavaScript + Vite  
**Styling:** Tailwind CSS 4  
**Primary Goal:** Safe, fast, private, local code optimization and file management.

# Ikazuchi-App
