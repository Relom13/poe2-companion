---
description: Fundamental, non-negotiable project rules for PoE 2 Companion (Zero-Ban Architecture).
---

# Reglas Fundamentales del Proyecto — PoE 2 Companion

Este archivo define las reglas obligatorias que cualquier agente o desarrollador debe cumplir **sin excepción** al diseñar, elegir dependencias, escribir o modificar código en este repositorio.

---

## 1. REGLA SUPREMA (INQUEBRANTABLE): Arquitectura "Zero-Ban" y Cumplimiento Estricto de los ToS de GGG

Ninguna funcionalidad, librería/dependencia, prueba o script del proyecto puede violar los **Terms of Use (ToS — Sección 7)** ni las **Developer API Guidelines** de **Grinding Gear Games (GGG)**, ni siquiera entrar en las "zonas grises" que usan otras herramientas comunitarias.

Nuestro principio de diseño es **"Aislamiento Total del Proceso del Juego"**: para Windows y para cualquier sistema anti-cheat de PoE 2, esta aplicación debe comportarse exactamente igual que tener abierto el Bloc de Notas y un navegador web al lado del juego.

### Prohibiciones técnicas absolutas (NUNCA implementar ni instalar librerías que lo hagan)

1. **Cero contacto con el proceso o memoria de PoE 2**:
   - Prohibido abrir handles al proceso del juego (`OpenProcess`), enumerar módulos/hilos del juego, leer o escribir memoria RAM, o inyectar DLLs.
   - Prohibido usar *hooks* gráficos sobre DirectX / Vulkan / DXGI (a diferencia de plataformas intrusivas como Overwolf).
2. **Cero simulación de teclado o ratón (Cerrando la zona gris de `SendInput`)**:
   - **Prohibido simular pulsaciones o clics hacia el juego**, incluyendo `SendInput`, `keybd_event`, `mouse_event`, `PostMessage` o `SendMessage` (ni siquiera para enviar `Ctrl+C` automáticamente ni para escribir comandos en el chat como `/hideout`).
   - Prohibido instalar librerías de simulación de inputs (`enigo`, `rdev`, `autopilot`, `robotjs`, AutoHotkey, etc.).
   - Prohibido instalar *hooks* globales de bajo nivel que intercepten el teclado o ratón (`SetWindowsHookEx` con `WH_KEYBOARD_LL` o `WH_MOUSE_LL`). Para atajos propios de nuestra interfaz solo se permite la API estándar del sistema `RegisterHotKey`.
   - *Cómo se inspecciona un ítem*: El usuario pulsa el `Ctrl+C` (o `Ctrl+Alt+C`) **nativo del propio PoE 2** sobre el objeto, y nuestra app simplemente lee el portapapeles de Windows de forma pasiva.
3. **Cero captura de pantalla, lectura de píxeles u OCR**:
   - Prohibido capturar frames de la ventana del juego (`BitBlt`, `PrintWindow`, DXGI Desktop Duplication) o hacer lectura de píxeles / OCR sobre la pantalla.
4. **Cero inspección de red o modificación de archivos del juego**:
   - Prohibido capturar paquetes (*packet sniffing*) o interceptar tráfico del cliente.
   - Prohibido leer, desempaquetar o modificar `Content.ggpk`, `.bundle.bin`, shaders o cualquier archivo interno del cliente (salvo la lectura pasiva en texto plano de `Client.txt` / `LatestClient.txt` si se requiere).
5. **Cero uso de `POESESSID` y cumplimiento estricto de las APIs de GGG**:
   - **Prohibido pedir, guardar o usar la cookie `POESESSID`** del usuario (riesgo de seguridad y de bloqueo automatizado de cuenta). Solo se usarán endpoints públicos sin sesión o **OAuth 2.1 oficial de GGG** si en el futuro se requiere acceso autorizado.
   - Prohibido hacer *scraping* de páginas HTML de `pathofexile.com` o ingeniería inversa de APIs internas no documentadas.
   - **Cabecera `User-Agent` honesta y obligatoria**: Prohibido falsear `User-Agent` de navegador. Toda petición a GGG debe identificarse claramente siguiendo el formato oficial (`<AppName>/<Version> (contact: <contacto>)` o `OAuth <clientId>/<version> (contact: <contacto>)`).
   - **Control dinámico de Rate-Limit + Circuit Breaker**:
     - Parsear dinámicamente en cada respuesta `X-Rate-Limit-Policy`, `X-Rate-Limit-Rules`, `X-Rate-Limit-*-State` y `Retry-After`.
     - Las consultas a la API de Trade **nunca se dispararán automáticamente en bucle** por cada `Ctrl+C`: el análisis local del ítem es 100% offline e instantáneo, y la consulta de precio online requiere confirmación/clic explícito o *cooldown* estricto con caché local.
     - Si la API devuelve `429` o errores `4xx` repetidos, activar un *circuit breaker* inmediato con *exponential backoff* (GGG penaliza cuentas/IPs que envían peticiones inválidas `4xx` repetidas).
6. **Aviso legal obligatorio de GGG**:
   - La interfaz ("About" / pie de app) y el `README.md` deben incluir visiblemente el aviso exigido por las *Developer Guidelines*: *"This product isn't affiliated with or endorsed by Grinding Gear Games in any way."*

### Fuentes de datos 100% seguras y permitidas
- **Portapapeles del SO (pasivo)**: Escucha estándar del portapapeles de Windows cuando el usuario pulsa `Ctrl+C` / `Ctrl+Alt+C` nativamente en PoE 2.
- **Logs de texto (`Client.txt` / `LatestClient.txt`)**: Solo apertura en modo lectura compartida (`FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE`) para no bloquear jamás la escritura del juego.
- **APIs públicas oficiales y datasets estáticos comunitarios**: PoE 2 Trade API oficial, datos estáticos predescargados (`RePoE` / `poe2db` / `poe.ninja`) y códigos XML/Base64 de *Path of Building 2*.

---

## 2. Idioma del Proyecto y del Cliente de Juego
- **Idioma del juego soportado**: **Inglés (`English`)**. Todos los parsers de objetos del portapapeles, *stats*, nombres base, gemas, pasivas y consultas a la API trabajarán exclusivamente sobre el cliente de PoE 2 en inglés.
- **Idioma de la aplicación y del código**:
  - Interfaz de usuario (UI) de la app: **Inglés** (para mantener coherencia 1:1 con los términos exactos del juego: *Prefixes, Suffixes, Item Level, Exalted Orb*, nombres de pasivas y gemas).
  - Código fuente (variables, funciones, tipos, commits y comentarios técnicos): **Inglés**.

---

## 3. Doble Modo de Visualización (Overlay + Segundo Monitor)
La aplicación debe soportar desde su base arquitectónica **ambos modos de uso**:
1. **Modo Segundo Monitor (Desktop Window)**: Ventana estándar redimensionable con panel completo (guía de build/pasivas/gemas abierta permanentemente, historial de ítems copiados, asistente de crafteo detallado y tasador).
2. **Modo Overlay (In-Game Popup / Panel)**: Ventana de sistema sin bordes y transparente (`Always on Top`, para usar con PoE 2 en *Windowed Fullscreen*), que muestra tarjetas compactas sin robar el foco del juego en combate y se oculta/muestra mediante `RegisterHotKey` o clic fuera.

---

## 4. Arquitectura Modular, Ligera e Incremental
- **Núcleo desacoplado**: El core (escucha de portapapeles, parser de ítems de PoE 2, cliente HTTP con *rate-limiter* de GGG, configuración y gestión de ventanas) debe estar separado de los módulos funcionales:
  1. Módulo **Price Checker** (Tasador)
  2. Módulo **Build & Leveling Guide** (Pasivas y Gemas)
  3. Módulo **Crafting Assistant** (Ayuda de Crafteo)
- **Rendimiento**: Impacto mínimo en CPU, RAM y GPU en segundo plano para no afectar jamás los FPS ni el *frame pacing* de PoE 2.

---

## 5. Stack Tecnológico Oficial y Dependencias Prohibidas

- **Framework de escritorio**: **Tauri v2** (núcleo nativo en **Rust Stable** + interfaz en **React 19, TypeScript, Vite y Tailwind CSS**).
- **Control de ventanas y atajos**:
  - `tauri` v2 con soporte multi-ventana (`main` para segundo monitor + `overlay` transparente `Always on Top`).
  - `tauri-plugin-global-shortcut` (usa `RegisterHotKey` estándar del sistema operativo, nunca *hooks* `WH_KEYBOARD_LL`).
  - Lectura pasiva de portapapeles de solo lectura (`arboard`), jamás escritura ni simulación de `Ctrl+C`.
- **Cliente HTTP**: `reqwest` con `rustls-tls` y **sin cookie store** (imposibilidad arquitectónica de almacenar `POESESSID`).
- **Crates y librerías terminantemente prohibidos**: `enigo`, `rdev`, `autopilot`, `device_query`, `screenshots`, `xcap`, `scrap`, `winapi` con módulos de *memory/process/hook/input*, `windows` con *Process/Memory/Hooks/Input/Graphics capture*, `sysinfo`, `pcap`.
- **Auditoría automatizada obligatoria**: `src-tauri/tests/zero_ban_audit.rs` debe pasar siempre antes de dar por válida cualquier build o cambio.
