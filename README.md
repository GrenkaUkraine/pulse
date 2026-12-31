<p align="center">
  <img src="apps/pulse-ide/src-tauri/icons/128x128.png" alt="" width="80">
</p>

<h1 align="center">Pulse IDE</h1>
<p align="center"><strong>Visual programming for microcontrollers</strong></p>

Pulse IDE is a desktop editor for building firmware with nodes. Connect
execution and data pins, inspect the generated C++, and upload the firmware to
your board from the editor.

![Pulse IDE showing an Arduino Uno Blink graph with two Digital Write nodes and two one-second delays](assets/readme/pulse-uno-blink.png)

> [!NOTE]
> Pulse IDE is in active development. The first public alpha is in preparation.

## Features

- Build graphs for control flow, typed values, digital I/O, and serial communication.
- Organize projects with variables, folders, custom functions with multiple
  outputs, and events with typed parameters.
- Browse generated C++ files and jump from a compiler error to the affected
  node in its graph.
- Build and upload firmware with PlatformIO, then read and send serial data
  from the built-in Serial Monitor.

## Hardware and alpha roadmap

**Arduino Uno** is the currently supported board.

The public alpha targets additional Arduino boards and at least one
ESP32 board. Each target will be checked for firmware generation, build, upload,
and serial communication before it is listed as supported.

## Getting started

### Run from source

Use a current stable Rust toolchain, Node.js 22.12 or newer, and npm.
Install the system dependencies for your operating system. See the
[Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/).

From the repository root:

```sh
cd apps/pulse-ide
npm ci
npm run tauri dev
```

To build the desktop app, run `npm run tauri build` from `apps/pulse-ide`.
Pulse IDE prepares a managed PlatformIO environment for firmware builds. The
initial setup downloads the toolchain and board packages.

### Try a first project

1. Create a project for **Arduino Uno** and let project preparation finish.
2. In the main graph, connect **On Loop** → **Serial Print (String)** → **Delay**.
   Set **Value** to `Hello from Pulse!` and **Duration (ms)** to `1000`.
3. To see the generated C++, enable **Show Generated Files** in the **Project**
   panel and open `src/main.cpp`.
4. Connect the board and select its serial port. In **Run**, open the
   **Upload** tab and start the upload.
5. Open **Serial Monitor** and click **Connect**. The message appears about once
   a second at the project's serial baud rate, which defaults to `9600` on Arduino Uno.

## Tech Stack

<p>
  <img alt="Rust" src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white">
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri_2-24C8DB?style=for-the-badge&amp;logo=tauri&amp;logoColor=black">
  <img alt="React" src="https://img.shields.io/badge/React-20232A?style=for-the-badge&amp;logo=react&amp;logoColor=61DAFB">
  <img alt="TypeScript" src="https://img.shields.io/badge/TypeScript-3178C6?style=for-the-badge&amp;logo=typescript&amp;logoColor=white">
  <img alt="React Flow" src="https://img.shields.io/badge/React_Flow-1A192B?style=for-the-badge">
  <img alt="Vite" src="https://img.shields.io/badge/Vite-646CFF?style=for-the-badge&amp;logo=vite&amp;logoColor=white">
  <img alt="Tailwind CSS" src="https://img.shields.io/badge/Tailwind_CSS-06B6D4?style=for-the-badge&amp;logo=tailwindcss&amp;logoColor=white">
  <img alt="Radix Themes" src="https://img.shields.io/badge/Radix_Themes-CC3363?style=for-the-badge&amp;logo=radixui&amp;logoColor=white">
</p>

## Development

See [AGENTS.md](AGENTS.md) for repository conventions and the workspace layout.

If you report a problem, include your operating system, board, reproduction
steps, and any relevant build output or a minimal `.pulse` project.

## License

Pulse IDE is distributed under the [Pulse IDE Source-Available License](LICENSE).
See [Third-party notices](THIRD_PARTY_NOTICES.md) for dependency licenses.
