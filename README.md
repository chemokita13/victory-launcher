# ⚡ VIctory Launcher & Manager

<div align="center">

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20(x64)-0078d4?logo=windows)](https://microsoft.com/windows)
[![DirectX 12](https://img.shields.io/badge/DirectX-12%20Ultimate%20(SM%206.6)-ff69b4?logo=directx)](https://developer.microsoft.com/en-us/games/graphics/)
[![Built with Tauri](https://img.shields.io/badge/Framework-Tauri%20v2%20%2B%20Rust-brightgreen?logo=tauri)](https://tauri.app/)
[![GitHub Stars](https://img.shields.io/github/stars/your-username/victory-launcher?style=social)](https://github.com/your-username/victory-launcher)

**El centro de control visual definitivo para ejecutar títulos de Xbox Series en PC a través de la capa de compatibilidad VIctory.**

*Diseñado para hacer accesible la tecnología de compatibilidad nativa a cualquier usuario, sin necesidad de tocar la terminal, compilar código ni memorizar comandos.*

[Características](#-características-principales) • [Blindaje Legal](#-blindaje-legal-anti-takedown) • [Estrategia Star-Magnet](#-estrategia-para-conseguir-estrellas-star-magnet) • [Hitos Paso a Paso](#-hitos-de-desarrollo-paso-a-paso) • [Aviso Legal](#-aviso-legal)

---

</div>

## 📖 Visión del Proyecto

El proyecto original **VIctory** es una hazaña de ingeniería: una capa de compatibilidad que ejecuta código de títulos de Xbox Series directamente sobre Windows y DirectX 12. Sin embargo, su barrera de entrada para el usuario convencional es enorme:
- Requiere instalar Rust, SDKs de C++ y herramientas de compilación MSVC.
- Exige configurar a mano archivos `.toml` y variables de entorno crípticas (`VICTORY_THIN=1`, `VICTORY_RELAY=2`, etc.).
- Requiere ejecutar scripts de PowerShell y comandos CLI para compilar shaders y arrancar el juego.

**VIctory Launcher** nace como un proyecto independiente y de código abierto para resolver esta brecha: ofrecer una **interfaz gráfica moderna, elegante y de 1 solo clic** que automatiza la verificación del sistema, la gestión de volcados legales, la optimización gráfica y el lanzamiento del juego.

---

## 🛡️ Blindaje Legal Anti-Takedown (Objetivo A)

Para garantizar la supervivencia del repositorio en GitHub frente a reclamaciones por derechos de autor (DMCA) o disputas de marcas registradas (Take-Two Interactive / Rockstar Games / Microsoft), el proyecto se rige por una política estricta inspirada en emuladores consolidados (como Dolphin, RPCS3, Ryujinx y PCSX2):

### 1. Naming y Marca Neutral (Evitar infracción de marcas registradas)
* **Regla:** El repositorio, el ejecutable y el nombre de la app se denominan **VIctory Launcher** (o *Aegis Manager*).
* **Prohibido:** NUNCA utilizar en el título del repositorio nombres comerciales protegidos como *"GTA VI Launcher"*, *"Grand Theft Auto"*, o el logo oficial de Rockstar Games. Esto atraería bots de escaneo de marcas y solicitudes de derribo inmediatas.
* **Descripción adecuada:** *"Interfaz gráfica de usuario y gestor de configuración para la capa de compatibilidad VIctory (Xbox Series a PC)"*.

### 2. Cero Material Propietario (Regla de Oro)
* El repositorio **NO contiene ni distribuirá jamás**:
  - Binarios del juego, ejecutables (`.exe`), bibliotecas (`.dll`) o volcados de datos (`.rpf`, `.iso`, etc.).
  - Claves criptográficas, certificados de consola o archivos de descifrado.
  - Arte oficial protegido por copyright (posters, renders oficiales o música del juego).
* La interfaz únicamente utiliza **iconografía propia (Lucide/Heroicons), diagramas vectoriales genéricos y arte comunitario libre de derechos**.

### 3. Filosofía Clean-Room y Frontend Aislado
* Esta aplicación es estrictamente una **interfaz gráfica externa / orquestador**.
* Interactúa con los binarios de VIctory de forma desacoplada mediante llamadas a procesos, variables de entorno y lectura/escritura de archivos de configuración estándar (`victory.toml`).
* No altera protecciones anticopia ni provee mecanismos de evasión de DRM.

### 4. Política Anti-Piratería en la Comunidad
* Plantillas de *Issues* y *Pull Requests* con filtro preventivo: cualquier solicitud, enlace o discusión que mencione cómo descargar juegos pirateados o comparta enlaces warez será cerrada y baneada de inmediato.
* El software únicamente valida carpetas que el propio usuario proporcione en su almacenamiento local.

---

## ⭐ Estrategia para Conseguir Estrellas ("Star-Magnet") (Objetivo B)

Para que el proyecto se vuelva viral y alcance miles de estrellas en GitHub, implementa factores clave de éxito de los launchers más populares:

1. **Experiencia "Zero-Terminal" (Todo en 1 clic):**
   - El usuario descarga un único instalador `.exe` o versión portable.
   - No necesita tener instalado Node, Python, Rust ni Visual Studio.

2. **Asistente de Compatibilidad de Hardware (Pre-flight Check):**
   - Análisis instantáneo al abrir la app:
     - ✅ Soporte de CPU (AVX2 verificado).
     - ✅ GPU compatible con Direct3D 12 Feature Level 12_2 / Shader Model 6.6.
     - ✅ Verificación de VRAM dedicada (Recomendado 16-24 GB) y memoria RAM del sistema (32 GB / 64 GB).
     - ⚠️ Advertencias inteligentes si el hardware es insuficiente, evitando cuelgues inesperados.

3. **Validador Visual del Volcado:**
   - Selector visual de carpeta con barra de estado: comprueba si están presentes el archivo `MicrosoftGame.config`, el ejecutable y las DLLs requeridas antes de intentar arrancar.

4. **Traductor de Shaders con Barra de Progreso:**
   - Sustituye la terminal opaca por una barra de progreso fluida y animada que muestra el avance de la traducción anticipada de shaders (`victory translate` / `victory warm`).

5. **Perfiles de Rendimiento Preconfigurados:**
   - 🎮 **Perfil Serie S (Rendimiento / VRAM baja):** Resolución 1080p, configuración liviana, menor carga de memoria.
   - 🚀 **Perfil Serie X Equilibrado (1440p / 4K FSR):** Activa el escalado FSR de PC (calidad/balanceado) y parches de rendimiento.
   - 🌟 **Modo Trazado de Rayos (RT On):** Iluminación indirecta completa para GPUs de alta gama (RX 7900 XTX / RTX 4080+).

6. **Mapeo Visual de Teclado y Ratón:**
   - Selector gráfico para alternar entre control por Gamepad (XInput) y el esquema PC de GTA V (apuntado con ratón, teclas de acción reasignables).

7. **Diseño de Interfaz "Gaming / Cyber-Modern":**
   - UI oscura pulida con efectos glassmorphism, paleta moderna y telemetría en tiempo real (FPS estimados, uso de VRAM y tiempos de cuadro).

---

## 🗺️ Hitos de Desarrollo Paso a Paso

A continuación se detalla la hoja de ruta integral para el desarrollo y publicación del proyecto:

```mermaid
flowchart TD
    H1["Hito 1: Cimientos y Blindaje Legal"] --> H2["Hito 2: Arquitectura y Configuración"]
    H2 --> H3["Hito 3: Diagnóstico de Hardware y Volcado"]
    H3 --> H4["Hito 4: Motor de Configuración y Perfiles"]
    H4 --> H5["Hito 5: Gestor de Shaders y Ejecución"]
    H5 --> H6["Hito 6: Interfaz Gráfica Moderna (UI/UX)"]
    H6 --> H7["Hito 7: Distribución, CI/CD y Lanzamiento"]
```

### 📍 Hito 1: Cimientos y Blindaje Legal del Repositorio
- [x] Inicializar repositorio Git independiente (`main`).
- [x] Configurar `.gitignore` blindado que impida subir accidentalmente archivos de juego (`.exe`, `.dll`, `.rpf`, `.xvc`, etc.).
- [x] Incluir licencia de código abierto (GPL v3.0).
- [ ] Crear plantillas de GitHub (`.github/ISSUE_TEMPLATE/`):
  - Reporte de errores técnicos.
  - Solicitud de características.
  - Aviso estricto contra la piratería y bloqueo de consultas sobre enlaces ilegales.
- [ ] Redactar Código de Conducta y Política de Contribución (`CONTRIBUTING.md`).

### 📍 Hito 2: Arquitectura Técnica de la GUI
- [ ] **Selección de stack de alto rendimiento:** **Tauri v2 + Rust backend + React (TypeScript) + TailwindCSS**.
  - *¿Por qué Tauri?* Genera un binario nativo de menos de 15 MB, consume apenas 30-40 MB de RAM (frente a los más de 300 MB de Electron) y permite interacción directa y segura con la API de Windows y Direct3D.
- [ ] Configurar el entorno base del proyecto Tauri con empaquetado para Windows x64.
- [ ] Establecer el canal de comunicación bidireccional (IPC / Tauri Commands) entre la interfaz gráfica y los procesos nativos del sistema.

### 📍 Hito 3: Diagnóstico de Hardware y Verificación de Volcado
- [ ] **Módulo de Detección de Sistema:**
  - Consulta de instrucciones CPU (detección de flag AVX2 nativo en Rust).
  - Consulta DXGI / Direct3D 12: adaptador primario, fabricante (AMD/NVIDIA/Intel), nivel de Shader Model (SM 6.6) y VRAM dedicada disponible.
  - Detección de memoria RAM total del sistema y espacio en archivo de paginación (*commit limit*).
- [ ] **Módulo de Validación de Directorio de Juego:**
  - Selector de carpeta nativo de Windows.
  - Comprobador de integridad: presencia de `MicrosoftGame.config`, extracción del Title ID, verificación de ejecutables principales y dependencias DLL adyacentes.
  - Visualización del estado del volcado en semáforo (Verde: listo | Amarillo: faltan DLLs opcionales | Rojo: carpeta incompleta).

### 📍 Hito 4: Gestor de Configuración y Presets
- [ ] **Generador dinámico de `victory.toml`:**
  - Asignación de rutas automáticas para `game_dir`, `cache_dir` y `data_dir` fuera del repositorio.
  - Configuración opcional de la ruta del SDK de AMD FidelityFX (`amd_fidelityfx_upscaler_dx12.dll`).
- [ ] **Presets Gráficos de 1 Clic:**
  - Selector de consola de emulación (`Series S` vs `Series X`).
  - Interruptor de FSR 4K (Quality, Balanced, Performance).
  - Interruptores de optimización de renderizado (`VICTORY_THIN`, `VICTORY_RELAY`, `VICTORY_PORT_CONSTANTS`, etc.).
  - Toggle de Ray Tracing con advertencia de consumo de rendimiento.
  - Personalización de controles: activación de modo teclado/ratón GTA V y sensibilidad.

### 📍 Hito 5: Gestor de Shaders y Orquestador de Ejecución
- [ ] **Precompilación de Shaders interactiva:**
  - Lanzamiento del comando `victory translate` en un subproceso en segundo plano.
  - Captura y parseo del flujo de salida (stdout) en tiempo real para alimentar una barra de progreso visual (total de shaders traducidos vs restantes).
- [ ] **Lanzador del Proceso (`Play Engine`):**
  - Orquestación segura de la ejecución mediante subproceso sin congelar la interfaz.
  - Captura de logs en tiempo real accesibles desde una pestaña "Consola de Diagnóstico" integrada en la GUI.
  - Monitor de errores comunes (ejemplo: Windows Error 1455 por falta de memoria virtual) con sugerencias automáticas de solución al usuario.

### 📍 Hito 6: Diseño de Interfaz de Usuario (UI/UX)
- [ ] **Diseño Cyber-Glass:**
  - Pantalla principal ("Dashboard"): botón gigante de "JUGAR", selector de juego/perfil, estado del hardware.
  - Pestaña "Ajustes Gráficos": selectores visuales con explicaciones sencillas (ejemplo: *"Activa esto si tu GPU tiene menos de 16 GB de VRAM"*).
  - Pestaña "Controles": mapa interactivo de teclado y mando Xbox.
  - Pestaña "Diagnóstico y Logs": visualizador con filtros de advertencias y opción de copiar reporte de fallo para GitHub.
- [ ] Animaciones de transición fluidas y compatibilidad completa con navegación por mando/teclado.

### 📍 Hito 7: Distribución, CI/CD y Lanzamiento Público
- [ ] Configurar **GitHub Actions CI/CD**:
  - Compilación automática en la nube en cada commit o tag de versión.
  - Generación de artefactos de release: instalador `.msi` y archivo ejecutable portable `.zip`.
- [ ] **Kit de Lanzamiento para Máxima Difusión (Viralidad):**
  - Capturas de pantalla en alta definición y animaciones `.gif` del funcionamiento de la app para el `README.md`.
  - Badges interactivos y documentación para novatos.
  - Publicación y anuncio en comunidades de emulación y gaming en PC (Reddit r/emulation, r/pcgaming, foros especializados), respetando las normas y destacando el carácter de código abierto y no propietario.

---

## 🛠️ Tecnologías Empleadas

| Componente | Tecnología | Motivo |
| :--- | :--- | :--- |
| **Backend / Core** | Rust 2024 + Tauri v2 | Seguridad de memoria, velocidad nativa, integración directa con APIs de Windows. |
| **Frontend** | React 19 + TypeScript + Vite | Reactividad rápida, ecosistema robusto y mantenimiento tipado. |
| **Estilos & UI** | Tailwind CSS + Lucide Icons | Interfaz moderna, modo oscuro por defecto y estética gaming premium. |
| **Empaquetado** | WiX Toolset / Tauri Bundler | Crea instaladores ligeros de Windows firmados sin dependencias externas. |

---

## ⚖️ Aviso Legal

Este proyecto es un software independiente de código abierto distribuido bajo la licencia GPL v3.0.

- **Sin Afiliación:** Este proyecto no está respaldado, patrocinado, asociado ni afiliado de ninguna manera con Rockstar Games, Take-Two Interactive, Microsoft Corporation ni ninguna de sus subsidiarias.
- **Sin Activos Comerciales:** Este repositorio no distribuye, contiene ni enlaza a ningún archivo protegido por derechos de autor, código del juego ni material comercial.
- **Uso Legítimo:** El software está concebido exclusivamente como una herramienta de frontend para interactuar con capas de compatibilidad legales y volcados obtenidos de manera legítima por los propietarios del software original para fines de interoperabilidad y preservación.
