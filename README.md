# ClipStack      
     
Gestor de portapapeles para Windows 11 enfocado en velocidad, privacidad y bajo consumo de memoria. Nace para evitar el cambio constante entre ventanas al copiar varios textos o imágenes seguidas, manteniendo un historial temporal accesible mediante atajos globales sin arrastrar estilos ni fondos HTML de páginas web.

<!--
Cuando guardes tus capturas finales en docs/, puedes activar la imagen quitando estas líneas de comentario:
![Vista principal de ClipStack](docs/preview.png)
-->
 
## Cómo funciona  

ClipStack corre oculto en segundo plano junto al reloj de Windows. Cada vez que copias texto o una imagen (`Ctrl + C` o `Win + Shift + S`), un monitor de eventos de Windows lo captura al instante sin consultar el portapapeles por intervalos. Si es texto, elimina espacios invisibles y saltos de línea excesivos; si es una captura o foto, la comprime a PNG en memoria y genera una miniatura ligera para la interfaz.

El almacén mantiene hasta 20 elementos recientes. Cualquier elemento se puede fijar arriba para que no se elimine al llegar al límite ni al vaciar el historial.

Para distinguir una imagen de otra al buscar, ClipStack combina el título de la ventana donde se copió, la descripción `alt` del HTML cuando proviene de un navegador y el motor local de reconocimiento de texto de Windows 11 (`Windows.Media.Ocr`) ejecutándose en un hilo separado. El buscador filtra por palabras sueltas sin importar el orden ni los acentos, y busca también por texto extraído de capturas o medidas en píxeles. Además, cualquier elemento se puede renombrar manualmente con `F2`.

## Atajos y controles

Se priorizaron combinaciones globales que no choquen con atajos comunes de Windows 11, navegadores, Office o editores de código.

| Acción | Atajo o control | Contexto |
| --- | --- | --- |
| Abrir o cerrar ventana | `Alt + V` | Global (o clic izquierdo en el reloj) |
| Cambiar último pegado (anterior / siguiente) | `Alt + Shift + Q` / `Alt + Shift + W` | Global (sin abrir la ventana) |
| Mover selección | Rueda del mouse o `↑` / `↓` | Con la ventana abierta |
| Pegar elemento | Clic izquierdo, `Enter` o `1`–`9` | Con la ventana abierta |
| Buscar y limpiar búsqueda | `/` y `Esc` | Con la ventana abierta |
| Fijar, renombrar o eliminar | `P`, `F2`, `Supr` | Con la ventana abierta (o clic derecho) |
| Ver texto extraído de una foto | `T` | Con la ventana abierta sobre una imagen con texto |

La rotación en vivo (`Alt + Shift + Q` / `W`) precarga el elemento en el portapapeles antes de simular `Ctrl + Z` y `Ctrl + V`, y usa una huella digital rápida de píxeles RGB para evitar que el monitor vuelva a guardar las imágenes que el propio programa coloca en el portapapeles. Como medida de seguridad, si no hubo actividad de copiado o pegado en los últimos 60 segundos, el programa pega directamente sin enviar `Ctrl + Z` para no deshacer trabajo previo por error.

## Privacidad y control del sistema

Antes de leer el portapapeles, ClipStack verifica las banderas de privacidad de Windows (`ExcludeClipboardContentFromMonitorProcessing`, `Clipboard Viewer Ignore` y `CanIncludeInClipboardHistory = 0`) que utilizan los gestores de contraseñas y las ventanas privadas de los navegadores. Cuando cualquiera está presente, la copia se ignora por completo. También se descartan textos mayores a 512 KB, imágenes sin comprimir de más de 36 MB y archivos PNG de más de 10 MB para mantener estable el consumo de RAM.

Desde el ícono en la bandeja del sistema se puede abrir la ventana, pausar temporalmente tanto la captura como los atajos globales, vaciar los elementos no fijados o cerrar la aplicación por completo.

## Arquitectura y estructura de archivos

La aplicación está construida con **Tauri v2**, utilizando **TypeScript, HTML y CSS puro** para la interfaz flotante y **Rust** para el manejo del portapapeles, atajos globales, simulación de teclado y llamadas nativas a la API de Windows 11.

```text
clipstack/
├── docs/                           Recursos gráficos y notas del proyecto
├── src/                            Frontend (TypeScript, HTML y CSS)
│   ├── components/ClipCard.ts      Constructor de filas y soporte de menú contextual
│   ├── services/clipboardService.ts Comunicación IPC y eventos hacia Rust
│   ├── state/clipStore.ts          Estado local, filtros y búsqueda multipalabra
│   ├── styles/main.css             Hoja de estilos y animaciones de la ventana
│   ├── types/clipboard.ts          Tipos TypeScript sincronizados con Rust
│   └── main.ts                     Lógica de interfaz, atajos internos y vistas
├── src-tauri/                      Backend nativo en Rust
│   ├── capabilities/default.json   Permisos de ventana en Tauri v2
│   └── src/
│       ├── clipboard/
│       │   ├── cleaner.rs          Limpieza de espacios invisibles y saltos de línea
│       │   ├── context.rs          Lectura de título de ventana activa y HTML alt
│       │   ├── listener.rs         Monitor en segundo plano del portapapeles
│       │   ├── ocr.rs              Integración local con Windows.Media.Ocr
│       │   └── privacy.rs          Detección de contenido privado y contraseñas
│       ├── input/
│       │   ├── hotkeys.rs          Registro de atajos globales y posición al cursor
│       │   └── paster.rs           Escritura al portapapeles y simulación de pegado
│       ├── storage/
│       │   └── manager.rs          Cola en memoria (20 elementos), pines y huellas RGB
│       ├── commands.rs             Comandos expuestos al frontend
│       ├── tray.rs                 Ícono y menú nativo en la bandeja de Windows
│       ├── lib.rs                  Configuración central de Tauri y ciclo de ventana
│       └── main.rs                 Punto de entrada en Windows
├── index.html                      Estructura base de la ventana
├── package.json                    Dependencias de Node y scripts de Tauri
└── tsconfig.json                   Configuración estricta de TypeScript
```

## Ramas del repositorio

El desarrollo sigue un flujo de dos ramas principales. La rama **`main`** conserva únicamente versiones estables y probadas que compilan sin errores. La rama **`dev`** concentra el trabajo activo y las pruebas por fases; cada bloque funcional (almacén, monitor, pegado rápido, privacidad, bandeja, pines y lector de texto) se integra y verifica primero en `dev` antes de fusionarse a `main`.

## Requisitos y ejecución en local

El proyecto está pensado para **Windows 11**. Para compilarlo o correrlo en desarrollo se necesita tener instalado Node.js, Rust con Cargo y las herramientas de compilación de C++ de Visual Studio (carga de trabajo *Desarrollo para el escritorio con C++*).

```bash
git clone https://github.com/Esteban342/clipstack.git
cd clipstack
npm install
npm run tauri dev
```

Para generar el ejecutable e instalador de producción en Windows:

```bash
npm run tauri build
```

## Limitaciones conocidas

El reconocimiento de texto usa el motor nativo de Windows 11 (`Windows.Media.Ocr`), por lo que funciona con precisión sobre capturas de pantalla, código y documentos impresos, pero no está diseñado para leer apuntes escritos a mano en papel. En Windows 11 con *Smart App Control* activado, la compilación local de binarios sin firma digital comercial puede requerir desactivar temporalmente esa protección durante el desarrollo.

## Autor y licencia

Desarrollado por Esteban ([github.com/Esteban342](https://github.com/Esteban342)). Distribuido bajo licencia MIT.
