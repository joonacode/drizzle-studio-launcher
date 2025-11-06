# 🪄 Drizzle Studio Launcher

A lightweight **desktop launcher for Drizzle Studio**, built with [Tauri](https://tauri.app/), [React](https://react.dev/), and the [Drizzle Gateway](https://gateway.drizzle.team/).

This app lets you open and use **Drizzle Studio** in a dedicated desktop window — no need to keep a browser tab open.
It automatically detects when your local Drizzle Gateway is running on `http://localhost:4983` and loads the Studio UI natively.

---

## 🚀 Features

* 🖥️ Launch Drizzle Studio as a standalone desktop app
* 🔍 Auto-detects when the local Drizzle Gateway is running
* 🔄 Automatically connects to `http://localhost:4983`
* ⚡ Built with Tauri + React — fast, lightweight, and secure
* 🧩 Works cross-platform (macOS, Windows, Linux)

---

## 🧰 Prerequisites

Before using this app, you must have **Drizzle Gateway** installed locally.

Follow the official [Drizzle Gateway Quick Start](https://gateway.drizzle.team/) guide to set it up.

Once installed, verify you can start it from your terminal:

```bash
~/drizzle-gateway/start
```

When running successfully, Drizzle Studio should be available at:

```
http://localhost:4983
```

---

## ⚙️ Development Setup

Clone this repository and install dependencies:

```bash
git clone https://github.com/joonacode/drizzle-studio-launcher.git
cd drizzle-studio-launcher
bun install
```

Then start the Tauri app in development mode:

```bash
bun tauri dev
```

> 💡 The app will automatically detect if `http://localhost:4983` is live and connect to it.
> If not, you’ll see a “Waiting for Drizzle Studio…” message until your gateway is ready.

---

## 🧭 Usage Guide

### 1️⃣ Start Drizzle Gateway manually

In a separate terminal:

```bash
~/drizzle-gateway/start
```

This launches the backend service powering Drizzle Studio.

### 2️⃣ Launch the desktop app

Run the app via:

```bash
bun tauri dev
```

or open the built `.app` / `.exe` from your release build.

### 3️⃣ Enjoy a native Drizzle Studio experience

Once the Drizzle Gateway is running, the desktop app will automatically redirect to the Studio UI:

```
http://localhost:4983
```

---

## 🧩 Building for Production

To generate a distributable desktop app (for macOS, Windows, or Linux):

```bash
bun tauri build
```

The compiled app will appear under:

```
src-tauri/target/release/
```

You can share this executable with your team — just remind them to start their local Drizzle Gateway first.

---

## 🧠 Troubleshooting

| Issue                                | Possible Cause                   | Solution                                                           |
| ------------------------------------ | -------------------------------- | ------------------------------------------------------------------ |
| `cannot execute binary file`         | Wrong gateway path or permission | Ensure you run the gateway manually from `~/drizzle-gateway/start` |
| “Timeout waiting for Drizzle Studio” | Gateway not started yet          | Start `~/drizzle-gateway/start` before launching the app           |
| Blank screen after load              | Studio not bound to port 4983    | Verify gateway config and check logs                               |

---

## 📦 Tech Stack

* [Tauri v2](https://tauri.app/)
* [React 19](https://react.dev/)
* [Vite](https://vitejs.dev/)
* [Drizzle Gateway](https://gateway.drizzle.team/)

---

> ⚠️ **Disclaimer**
>
> This project is an independent open-source launcher for [Drizzle Studio](https://orm.drizzle.team/).
> It does **not** include or redistribute Drizzle Gateway binaries.
> You must install and run the official Drizzle Gateway yourself, as described in the [Drizzle Gateway Quick Start Guide](https://gateway.drizzle.team/).
>
> 🧑‍💻 **Intended for local development use only.**
>
> All trademarks and software related to “Drizzle” are owned by their respective creators.
