<div align="center">

# ⚡ VIctory Launcher & Manager

### *The 1-Click Graphical Launcher for the VIctory Xbox Series to PC Compatibility Layer*

[![English](https://img.shields.io/badge/Language-English-blue?style=for-the-badge)](#)
[![Español](https://img.shields.io/badge/Idioma-Espa%C3%B1ol-orange?style=for-the-badge)](README.es.md)

<br/>

[![Latest Release](https://img.shields.io/badge/Release-v0.1.0--preview-7c3aed?style=for-the-badge&logo=github)](https://github.com/chemokita13/victory-launcher/releases)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20x64-0078d4?style=for-the-badge&logo=windows)](https://microsoft.com/windows)
[![DirectX 12](https://img.shields.io/badge/DirectX-12%20Ultimate%20(SM%206.6)-ec4899?style=for-the-badge&logo=directx)](https://developer.microsoft.com)
[![Zero Terminal](https://img.shields.io/badge/Experience-0%20Terminal%20(1--Click)-10b981?style=for-the-badge)](https://github.com/chemokita13/victory-launcher/releases)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-3b82f6?style=for-the-badge)](LICENSE)

<br/>

<p align="center">
  <b>Run Xbox Series titles natively on your PC without touching a terminal, without compiling source code, and without configuring obscure scripts.</b><br/>
  Designed so any gamer can experience native compatibility technology in seconds.
</p>

---

### 📥 Fast Download (Zero-Terminal)

No need to install Rust, Visual Studio, or Python. Just download and play:

| Package | Download Link | Description |
| :--- | :---: | :--- |
| **Windows Installer** | [**⬇️ Download VIctory-Launcher-Setup-x64.exe**](https://github.com/chemokita13/victory-launcher/releases) | 1-Click installer with desktop shortcuts. |
| **Portable Version (.zip)** | [**📦 Download VIctory-Launcher-Portable-x64.zip**](https://github.com/chemokita13/victory-launcher/releases) | No installation required. Unzip anywhere and launch. |

---

</div>

## 🌐 Language / Idioma
- 🇬🇧 **[English](README.md)** (Default)
- 🇪🇸 **[Español](README.es.md)** (Versión en Español)

---

## ✨ Why VIctory Launcher?

The underlying **VIctory** compatibility layer natively executes Xbox Series x86-64 code directly on Windows and DirectX 12. However, manual setup is notoriously complex: compiling from source, editing `.toml` files, and passing dozens of cryptic PowerShell environment flags.

**VIctory Launcher** eliminates every barrier with an intuitive, modern, automated interface:

```
┌─────────────────────────────────────────────────────────────────────────────┐
│ ⚡ VIctory Launcher — Cyber-Glass Control Center                            │
├─────────────────────────────────────────────────────────────────────────────┤
│  [🎮 Dashboard]  [⚡ Hardware]  [🛠️ Graphics]  [🎯 Controls]  [🔮 Shaders]   │
├─────────────────────────────────────────────────────────────────────────────┤
│  SYSTEM STATUS:                                                             │
│  ✅ CPU: AVX2 Verified       ✅ RAM: 32 GB OK        ✅ GPU: Direct3D 12 OK  │
│                                                                             │
│  GAME DUMP FOLDER:                                                          │
│  📁 D:\Games\Xbox\GTAVI_Dump\            [ ✅ Valid Decrypted Package ]    │
│                                                                             │
│  ACTIVE PRESET:                                                             │
│  [ 🎮 Series S (1080p) ]  [ ⚖️ Series X Balanced ]  [ 💎 Series X 4K FSR ]  │
│                                                                             │
│                ┌──────────────────────────────────────┐                     │
│                │        ▶   LAUNCH GAME (1-CLICK)     │                     │
│                └──────────────────────────────────────┘                     │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## 🚀 Quick Start in 3 Steps (Beginner's Guide)

### 1️⃣ Step 1: Download the application
Download the installer or portable `.zip` from the [Releases](https://github.com/chemokita13/victory-launcher/releases) page.

### 2️⃣ Step 2: Select your game folder
Launch **VIctory Launcher**. On the Dashboard, browse to your decrypted Xbox Series game folder.
- The app automatically verifies that `MicrosoftGame.config`, the main `.exe`, and companion `.dll` files are present.

### 3️⃣ Step 3: Choose your preset & click "LAUNCH GAME"
- **Using a 12–16 GB VRAM GPU?** Pick **"🎮 Series S (1080p)"** for optimal frame pacing and stability.
- **Using a 24 GB GPU (such as AMD RX 7900 XTX)?** Pick **"💎 Series X 4K FSR"** or enable **Ray Tracing**.
- Click the green **LAUNCH GAME** button. Everything else is handled automatically!

---

## 🌟 Key Features

### 🔍 Pre-Flight Hardware Diagnostics (Prevents Crashes)
- Scans your PC before booting: validates **AVX2**, **Direct3D 12 Shader Model 6.6**, and available VRAM.
- Automatically calculates system commit space to prevent Windows virtual memory **Error 1455**.

### 🎯 Full GTA V PC Keyboard & Mouse Support
- No gamepad? VIctory Launcher includes full PC-style keyboard and mouse emulation:
  - `F2` or `` ` `` (Tilde): Lock/unlock cursor for smooth mouse-look.
  - `Left Click`: Attack / Fire (RT)
  - `Right Click`: Aim Down Sights (LT)
  - `Shift` / `Space` / `F` / `R`: Sprint (A), Jump (X), Enter Vehicle (Y), Reload (B).
  - Adjustable sensitivity and mouse inversion sliders.

### 🔮 Ahead-Of-Time (AOT) Shader Precompiler
- Translates over 25,000 console binary shaders to Direct3D 12 (DXIL) before entering the world.
- Eliminates in-game stuttering with an interactive, real-time progress bar.

### 🛠️ Visual Performance & FSR Scaling Presets
- 1-click **AMD FidelityFX Super Resolution (FSR)** modes (Quality, Balanced, Performance).
- Direct render-patches toggle: constant heap and CBV bypasses (-8 ms frame time uplift on RX 7900 XTX).
- Ambient light settling fixes interior darkness when transitioning indoors.

---

## ❓ Frequently Asked Questions (FAQ)

<details>
<summary><b>What format does the game need to be in?</b></summary>
<br/>
The game must be a <b>loose, decrypted package dump</b> of the <b>Xbox Series X or Series S</b> release.
<br/><br/>
<ul>
  <li>❌ <b>DOES NOT WORK:</b> Unextracted ISO images, traditional PC installers, or encrypted <code>.xvc</code> / <code>.msixvc</code> store downloads.</li>
  <li>✅ <b>REQUIRED:</b> An extracted folder containing the main executable (<code>.exe</code>), title DLLs, data containers, and the <code>MicrosoftGame.config</code> manifest file in the root directory.</li>
</ul>
</details>

<details>
<summary><b>What performance should I expect today?</b></summary>
<br/>
The compatibility layer is actively being developed by open-source contributors:
<ul>
  <li><b>On AMD Radeon RX 7900 XTX (24 GB VRAM):</b> Approximately <b>19 to 22 FPS</b> outdoors with the Series S 1080p profile (~45 ms frame times).</li>
  <li><b>On 12–16 GB GPUs (RTX 4070 / RX 6700 XT):</b> Series S profile is strongly advised to prevent video memory exhaustion.</li>
  <li>This is an ongoing research project focused on feasibility and native translation; performance updates are released continuously.</li>
</ul>
</details>

<details>
<summary><b>Does this software include game files?</b></summary>
<br/>
<b>No.</b> Under strict copyright and legal compliance, this repository <b>does NOT contain, host, or distribute any game files, code, or assets</b>. You must provide your own legally acquired copy dumped from your console.
</details>

<details>
<summary><b>Does it work on Windows 10 and 11?</b></summary>
<br/>
Yes, fully compatible with both 64-bit Windows 10 (21H2+) and Windows 11 with Direct3D 12 Shader Model 6.6 support.
</details>

---

## 🖥️ System Requirements

| Component | Minimum Requirements | Recommended Specifications |
| :--- | :--- | :--- |
| **Operating System** | Windows 10 x64 (21H2+) | Windows 11 x64 (latest build) |
| **Processor (CPU)** | 4 cores with **AVX2** support (Intel 8th Gen+ / Ryzen 2000+) | 8+ cores (Intel 12th Gen+ / Ryzen 5000+) |
| **System Memory (RAM)** | 32 GB RAM + 30 GB paging file | **64 GB System RAM** |
| **Graphics Card (GPU)** | DirectX 12 GPU with Shader Model 6.6 & Mesh Shaders (12 GB VRAM) | **AMD Radeon RX 7900 XTX (24 GB VRAM)** or higher |
| **Storage** | Fast SSD (NVMe recommended) | PCIe 4.0 NVMe SSD |

---

## 🛡️ Legal Disclaimer & Policy Compliance

This project is an independent open-source software project licensed under the **GNU General Public License v3.0**.

- **No Affiliation:** This project is not affiliated with, endorsed by, sponsored by, or associated with Rockstar Games, Take-Two Interactive, Microsoft Corporation, or any of their subsidiaries.
- **No Commercial Assets:** This repository does not contain, distribute, or link to copyrighted game files, binaries, or encryption keys.
- **Interoperability Purpose:** Developed as a clean-room external frontend orchestrating open-source compatibility layers for technical research and legitimate software interoperability.

---

<div align="center">

**Find this project helpful? Leave a ⭐ Star on GitHub to support ongoing development!**

[Back to Top](#-victory-launcher--manager) • [Releases](https://github.com/chemokita13/victory-launcher/releases) • [Report Issue](https://github.com/chemokita13/victory-launcher/issues)

</div>
