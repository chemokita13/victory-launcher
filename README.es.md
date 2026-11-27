<div align="center">

# ⚡ VIctory Launcher & Manager

### *La interfaz gráfica definitiva de 1 solo clic para la capa de compatibilidad VIctory (Xbox Series a PC)*

[![English](https://img.shields.io/badge/Language-English-blue?style=for-the-badge)](README.md)
[![Español](https://img.shields.io/badge/Idioma-Espa%C3%B1ol-orange?style=for-the-badge)](#)

<br/>

[![Latest Release](https://img.shields.io/badge/Release-v0.1.0--preview-7c3aed?style=for-the-badge&logo=github)](https://github.com/chemokita13/victory-launcher/releases)
[![Platform](https://img.shields.io/badge/Plataforma-Windows%2010%20%2F%2011%20x64-0078d4?style=for-the-badge&logo=windows)](https://microsoft.com/windows)
[![DirectX 12](https://img.shields.io/badge/DirectX-12%20Ultimate%20(SM%206.6)-ec4899?style=for-the-badge&logo=directx)](https://developer.microsoft.com)
[![Zero Terminal](https://img.shields.io/badge/Uso-0%20Terminal%20(1--Click)-10b981?style=for-the-badge)](https://github.com/chemokita13/victory-launcher/releases)
[![License: GPL v3](https://img.shields.io/badge/Licencia-GPLv3-3b82f6?style=for-the-badge)](LICENSE)

<br/>

<p align="center">
  <b>Ejecuta títulos de Xbox Series en tu PC sin tocar la terminal, sin compilar código y sin configurar scripts complejos.</b><br/>
  Diseñado para que cualquier jugador pueda disfrutar de la tecnología de compatibilidad nativa en segundos.
</p>

---

### 📥 Descarga Rápida (Zero-Terminal)

No necesitas instalar Rust, ni Visual Studio, ni Python. Solo descarga y ejecuta:

| Versión | Enlace de Descarga | Descripción |
| :--- | :---: | :--- |
| **Instalador de Windows** | [**⬇️ Descargar VIctory-Launcher-Setup-x64.exe**](https://github.com/chemokita13/victory-launcher/releases) | Instalación guiada en un clic con accesos directos. |
| **Versión Portable (.zip)** | [**📦 Descargar VIctory-Launcher-Portable-x64.zip**](https://github.com/chemokita13/victory-launcher/releases) | Sin instalación. Descomprimir en cualquier carpeta y ejecutar. |

---

</div>

## 🌐 Language / Idioma
- 🇬🇧 **[English](README.md)** (Versión en Inglés - Por Defecto)
- 🇪🇸 **[Español](README.es.md)** (Español)

---

## ✨ ¿Por qué usar VIctory Launcher?

La capa de compatibilidad **VIctory** permite ejecutar código de títulos de Xbox Series directamente sobre Windows y DirectX 12. Sin embargo, su configuración manual habitual es intimidante: requiere compilar desde código fuente, editar archivos `.toml` a mano y escribir comandos de PowerShell con variables de entorno oscuras.

**VIctory Launcher** elimina todas esas barreras con una experiencia visual moderna, fluida y automatizada:

```
┌─────────────────────────────────────────────────────────────────────────────┐
│ ⚡ VIctory Launcher — Centro de Control Cyber-Glass                         │
├─────────────────────────────────────────────────────────────────────────────┤
│  [🎮 Dashboard]  [⚡ Diagnóstico]  [🛠️ Gráficos]  [🎯 Controles]  [🔮 Shaders] │
├─────────────────────────────────────────────────────────────────────────────┤
│  ESTADO DE HARDWARE:                                                        │
│  ✅ CPU: AVX2 Detectado      ✅ RAM: 32 GB OK        ✅ GPU: Direct3D 12 OK  │
│                                                                             │
│  UBICACIÓN DEL JUEGO:                                                       │
│  📁 D:\Juegos\Xbox\GTAVI_Dump\            [ ✅ Volcado Válido y Completo ] │
│                                                                             │
│  PERFIL SELECCIONADO:                                                       │
│  [ 🎮 Serie S (1080p) ]  [ ⚖️ Serie X Equilibrado ]  [ 💎 Serie X 4K FSR ]  │
│                                                                             │
│                ┌──────────────────────────────────────┐                     │
│                │        ▶   INICIAR JUEGO (1-CLICK)   │                     │
│                └──────────────────────────────────────┘                     │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## 🚀 Inicio Rápido en 3 Pasos (Guía para Principiantes)

### 1️⃣ Paso 1: Descarga la aplicación
Descarga el instalador o la versión portable desde la sección de [Releases](https://github.com/chemokita13/victory-launcher/releases).

### 2️⃣ Paso 2: Selecciona la carpeta de tu juego
Abre **VIctory Launcher**. En la pestaña principal, pulsa sobre **"Ubicación del Volcado"** y selecciona la carpeta donde tienes extraído tu juego legal de Xbox Series.
- La aplicación verificará automáticamente que contenga el archivo `MicrosoftGame.config`, el ejecutable y sus bibliotecas `.dll`.

### 3️⃣ Paso 3: Elige tu perfil y pulsa "INICIAR JUEGO"
- **¿Tienes una GPU de 16 GB o menos?** Selecciona **"🎮 Serie S (1080p)"** para la mejor fluidez y estabilidad.
- **¿Tienes una GPU de gama alta (como la RX 7900 XTX con 24 GB)?** Selecciona **"💎 Serie X 4K con FSR"** o activa el **Trazado de Rayos**.
- Pulsa el botón verde **INICIAR JUEGO**. ¡La aplicación se encargará de todo el trabajo técnico en segundo plano!

---

## 🌟 Características Principales

### 🔍 Diagnóstico Preventivo de Hardware (Evita Cuelgues)
- Analiza tu PC antes de arrancar: comprueba si tu procesador soporta **AVX2**, si tu GPU es compatible con **DirectX 12 Shader Model 6.6** y el estado de la VRAM.
- Avisa automáticamente si tu archivo de paginación de Windows es insuficiente para evitar el temido **Error de memoria 1455**.

### 🎯 Soporte Completo para Teclado y Ratón (Estilo GTA V PC)
- ¿No tienes mando? VIctory Launcher activa un mapeo nativo para teclado y ratón estilo PC:
  - `F2` o tecla `` ` `` (arriba del Tab): Bloquea y oculta el ratón para apuntado libre tipo shooter.
  - `Click Izquierdo`: Disparo (Gatillo RT)
  - `Click Derecho`: Apuntar con la mira (Gatillo LT)
  - `Shift` / `Espacio` / `F` / `R`: Sprint, Salto, Subir a vehículos y Recarga.
  - Sensibilidad e inversión de eje Y ajustables con deslizadores visuales.

### 🔮 Precompilador Visual de Shaders (Sin Stuttering)
- Traduce los más de 25,000 shaders binarios de consola a Direct3D 12 antes de entrar al mundo.
- Olvídate de los tirones en plena partida gracias a su barra de progreso interactiva en tiempo real.

### 🛠️ Ajustes de Rendimiento y Escalado FSR
- Selector visual de **AMD FidelityFX Super Resolution (FSR)** en modos Calidad, Equilibrado y Rendimiento.
- Activador de parches de optimización de memoria de renderizado (-8 ms de tiempo de cuadro en tarjetas AMD).
- Estabilización automática de iluminación ambiental en interiores.

---

## ❓ Preguntas Frecuentes (FAQ)

<details>
<summary><b>¿En qué formato debe estar el juego?</b></summary>
<br/>
El juego debe ser un <b>volcado descifrado en archivos sueltos (loose dump)</b> de la versión de <b>Xbox Series X o Series S</b>.
<br/><br/>
<ul>
  <li>❌ <b>NO sirven:</b> Imágenes ISO sin extraer, instaladores tradicionales de PC ni archivos <code>.xvc</code> cifrados de la tienda de Microsoft.</li>
  <li>✅ <b>SÍ sirve:</b> La carpeta extraída y descifrada que contiene el ejecutable principal (<code>.exe</code>), las DLLs asociadas del juego, las subcarpetas de datos y el archivo de manifiesto <code>MicrosoftGame.config</code> en la raíz.</li>
</ul>
</details>

<details>
<summary><b>¿Qué rendimiento puedo esperar hoy?</b></summary>
<br/>
La capa de compatibilidad se encuentra en desarrollo activo por la comunidad de código abierto:
<ul>
  <li><b>En AMD Radeon RX 7900 XTX (24 GB VRAM):</b> Ronda los <b>19 a 22 FPS</b> en exteriores con el perfil Serie S a 1080p, con tiempos de cuadro en torno a 45 ms.</li>
  <li><b>En tarjetas de 12-16 GB (NVIDIA RTX 4070 / RX 6700 XT):</b> Se recomienda el perfil Serie S y modo seguro para evitar la saturación de memoria de vídeo.</li>
  <li>Se trata de un proyecto experimental enfocado en la investigación y viabilidad técnica; se actualiza periódicamente con mejoras de rendimiento y estabilidad.</li>
</ul>
</details>

<details>
<summary><b>¿Este programa incluye el juego?</b></summary>
<br/>
<b>No.</b> Por motivos legales y de respeto a los derechos de autor, este repositorio <b>NO contiene ni distribuye ningún archivo, código, modelo ni asset del juego</b>. Debes proporcionar tu propia copia legal volcada desde tu consola.
</details>

<details>
<summary><b>¿Funciona en Windows 10 y Windows 11?</b></summary>
<br/>
Sí, es totalmente compatible con ambas versiones de 64 bits de Windows (requiere Direct3D 12 con Shader Model 6.6).
</details>

---

## 🖥️ Requisitos del Sistema

| Componente | Requisitos Mínimos | Requisitos Recomendados |
| :--- | :--- | :--- |
| **Sistema Operativo** | Windows 10 x64 (Versión 21H2 o superior) | Windows 11 x64 actualizado |
| **Procesador (CPU)** | 4 núcleos con soporte **AVX2** (Intel 8th Gen+ / Ryzen 2000+) | 8 núcleos o más (Intel 12th Gen+ / Ryzen 5000+) |
| **Memoria RAM** | 32 GB de RAM + 30 GB de archivo de paginación | **64 GB de RAM del sistema** |
| **Tarjeta Gráfica (GPU)** | GPU DirectX 12 con Shader Model 6.6 y Mesh Shaders (12 GB VRAM) | **AMD Radeon RX 7900 XTX (24 GB VRAM)** o superior |
| **Almacenamiento** | Disco SSD rápido (NVMe recomendado) | SSD NVMe PCIe 4.0 |

---

## 🛡️ Aviso Legal y Cumplimiento de Políticas (Legal Disclaimer)

Este proyecto es un software independiente de código abierto publicado bajo la licencia **GNU General Public License v3.0**.

- **Sin Afiliación:** Este proyecto no está respaldado, patrocinado, afiliado ni vinculado de ninguna manera con Rockstar Games, Take-Two Interactive, Microsoft Corporation ni ninguna de sus marcas o subsidiarias.
- **Sin Activos Comerciales:** Este repositorio no contiene, hospeda, distribuye ni facilita enlaces a material protegido por derechos de autor, binarios del juego ni claves de descifrado.
- **Propósito de Interoperabilidad:** Se trata de una interfaz gráfica desarrollada de forma aislada (*clean-room*) que actúa como orquestador externo de configuraciones sobre capas de compatibilidad de código abierto para fines de investigación técnica e interoperabilidad de software legítimo.

---

<div align="center">

**¿Te resulta útil el proyecto? ¡Déjanos una ⭐ estrella en GitHub para apoyar el desarrollo continuo!**

[Subir al inicio](#-victory-launcher--manager) • [Ver Releases](https://github.com/chemokita13/victory-launcher/releases) • [Reportar un Error](https://github.com/chemokita13/victory-launcher/issues)

</div>
