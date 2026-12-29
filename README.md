# TerraSprite 0.2 · Rust for Windows x64

- **[Windows x64 · App and resources (ZIP)](https://github.com/FranAdrian/TerraSprite/releases/latest/download/TerraSprite-Windows-x64.zip)** includes the compiled app, editable icons, logo, fonts, translations, licenses, and this guide.
- **[Windows x64 · App, resources and Rust source (ZIP)](https://github.com/FranAdrian/TerraSprite/releases/latest/download/TerraSprite-Windows-x64-with-source.zip)** includes everything above and the full project in `source/`.
- [Standalone TerraSprite.exe](https://github.com/FranAdrian/TerraSprite/releases/latest/download/TerraSprite.exe) runs on its own and is also used by the updater.

Extract either ZIP into a new folder you can write to and double-click **TerraSprite.exe** at the top level. No installation or compilation is required. GitHub's **Code → Download ZIP** and **Source code** links only include the source files.

The executable includes the interface, icons, fonts, and translations. TerraSprite stores your projects and preferences in your Windows user profile. The Rust version uses egui and OpenGL. It reads Windows XNB v5 files containing RGBA Texture2D textures directly, using an LZX decompressor written in Rust. You don't need XNA or .NET.

The interface starts in English. Go to **Edit → Preferences → Language** and choose English, Simplified Chinese, Hindi, Spanish, Modern Standard Arabic, French, Bengali, or Portuguese. Click **Save** to keep the selected language or **Cancel** to discard the preview.

## Getting started

1. In **My projects**, open a TerraSprite resource pack or click **New project**. TerraSprite saves the name and author in `pack.json`.
2. In the texture browser, open **Create Atlas** (**Crear Atlas** in Spanish). **Detect automatically** searches registered Steam libraries, common Steam and GOG installation paths, and several local game folders. To choose the Terraria installation folder or its **Content** or **Images** subfolder yourself, click **Select manually…**. TerraSprite checks for `Item_1.xnb`, remembers the local path, and opens the catalog. To switch installations, open **Create Atlas** again. When you reopen a project, the browser shows **Modified**. Click **All** to see the full catalog. Use the squares and lines buttons to switch between grid and list views, and choose **A-Z** or **Z-A** to sort by name. The search box on the right accepts file and folder names. TerraSprite generates thumbnails on demand.
3. Select a texture. Add a transparent layer with **Layer → New layer** or Ctrl+N. The top layer appears above the others. TerraSprite uses normal blending. **View original** displays the XNB in read-only mode.
4. In the browser, hold **Ctrl** and scroll over the textures to resize thumbnails in grid or list view. On the canvas, scroll to zoom and drag with the middle mouse button to pan. Alt-click to sample the visible color. Hold **Ctrl+Z** to undo several changes, or use **Ctrl+Y** or **Ctrl+Shift+Z** to redo them. Key repeat follows your Windows keyboard settings and works with custom shortcuts too. Right-click a color in the **Color** panel to add it to the project palette.
5. TerraSprite opens recognized sprite sheets one frame at a time. Select a thumbnail in the timeline or use the left and right arrow keys. To play or pause the animation, use the timeline button or **Frame → Play / Pause**. Pause playback before painting. C and V copy and paste the active layer's frame between cells of the same size. Empty cells remain available for editing. Under **Frames**, choose automatic detection, the full sheet, or a grid with an exact number of rows and columns. TerraSprite stores the frame layout and preview frame rate locally for each texture. Terraria controls playback speed in the game.
6. Ctrl+S saves both the composite PNG and the editable layers. Click the folder labeled with the project name to return to the browser. From there, **Steam Workshop** lets you open the resource pack folder or launch Terraria through Steam. Test the pack, then publish it through Workshop → Publish Resource Packs. Publishing directly from an external application requires [Steamworks permissions](https://partner.steamgames.com/doc/features/workshop/implementation).

## Windows updates

At startup, TerraSprite checks the latest commit on its GitHub branch in the background. A download icon appears after **View** when a newer commit has a published executable. Save or close any documents with pending changes, then click the icon. TerraSprite downloads and verifies the update, replaces the executable, and restarts. You can cancel the download. If the new executable fails to launch during the update, TerraSprite tries to restore the previous file.

The `.github/workflows/windows.yml` workflow runs the tests and builds the application on Windows. On the default branch, it publishes both ZIPs and the same **TerraSprite.exe** used by the updater under the tag `build-<SHA>`. At build time, TerraSprite reads the repository, branch, and commit from `GITHUB_REPOSITORY`, `GITHUB_REF_NAME`, and `GITHUB_SHA`. Local builds without this information check the default branch of [FranAdrian/TerraSprite](https://github.com/FranAdrian/TerraSprite) and can update to the first build published for the current commit. To distribute updates, you need a public release, GitHub Actions enabled, and write permission to publish releases. The editor keeps working offline.

## Development

Use stable Rust for Windows x64 and the Windows SDK from a Visual Studio Developer Command Prompt with `rc.exe` on your PATH, or use Rust GNU with MinGW and `windres`. The build script detects the optional local development environment. Close TerraSprite before replacing the executable.

```powershell
.\build.ps1
cargo test --release --locked
cargo test --release --locked -- --include-ignored --nocapture
```

If you downloaded the ZIP with source code, run these commands from `source/`. The build script creates the EXE and both ZIPs. Use `.\build.ps1 -OutputDirectory target/distribution` to keep them in a separate folder.

The second test command requires Terraria to be installed in Steam's default location. The UI test runs egui without opening any windows and uses a temporary project and a local texture.

The tool and control icons include adaptations of [Pixelarticons 2.4.2](https://github.com/halfmage/pixelarticons) by Gerrit Halfmann. See `PIXELARTICONS-LICENSE.txt` for the MIT license.


# TerraSprite 0.2 · Rust para Windows x64

- **[Windows x64 · Aplicación y recursos (ZIP)](https://github.com/FranAdrian/TerraSprite/releases/latest/download/TerraSprite-Windows-x64.zip)** incluye el programa compilado, iconos editables, logo, fuentes, traducciones, licencias y esta guía.
- **[Windows x64 · Aplicación, recursos y código Rust (ZIP)](https://github.com/FranAdrian/TerraSprite/releases/latest/download/TerraSprite-Windows-x64-with-source.zip)** incluye todo lo anterior y el proyecto completo en `source/`.
- [TerraSprite.exe independiente](https://github.com/FranAdrian/TerraSprite/releases/latest/download/TerraSprite.exe) funciona por sí solo y también lo usa el actualizador.

Extrae cualquiera de los dos ZIP en una carpeta nueva con permiso de escritura y haz doble clic en **TerraSprite.exe** en la raíz. No hace falta instalar ni compilar nada. Los enlaces **Code → Download ZIP** y **Source code** de GitHub solo incluyen el código fuente.

El ejecutable incluye la interfaz, los iconos, las fuentes y los idiomas. Los proyectos y las preferencias se crean en tu perfil de Windows. La versión Rust usa egui y OpenGL. Lee los XNB de Windows v5 Texture2D RGBA directamente con un descompresor LZX en Rust. No requiere XNA ni .NET.

La interfaz se inicia en inglés. En **Edit → Preferences → Language** elige inglés, chino simplificado, hindi, español, árabe estándar, francés, bengalí o portugués. Pulsa **Guardar** para conservar el idioma o **Cancelar** para descartar la vista previa.

## Flujo

1. En **Mis proyectos**, abre un paquete de TerraSprite o pulsa **Nuevo proyecto**. El nombre y el autor se incluyen en pack.json.
2. En el explorador abre **Crear Atlas** (**Create Atlas** en inglés). Con **Detectar automáticamente** se buscan las bibliotecas de Steam registradas, las rutas habituales de Steam y GOG y varias carpetas locales de juegos. Con **Seleccionar manualmente…** elige la carpeta de Terraria, **Content** o **Images**. Se comprueba que exista `Item_1.xnb`, se recuerda la ruta local y se abre el catálogo. Para cambiar de instalación vuelve a **Crear Atlas**. Al volver a abrir un proyecto se muestra **Modificadas**. Pulsa **Todas** para ver el catálogo, cambia entre cuadrícula y lista con los botones de cuadrados y líneas y ordena por nombre con **A-Z** o **Z-A**. El buscador de la derecha admite nombres y carpetas. Las miniaturas se crean bajo demanda.
3. Selecciona una textura. Añade una capa transparente con **Capa → Nueva capa** o Ctrl+N. La capa superior se dibuja encima. Se usa composición normal. **Ver original** muestra el XNB sin permitir pintar sobre él.
4. En el explorador, usa **Ctrl + rueda** sobre las texturas para ajustar el tamaño de las miniaturas en cuadrícula o lista. En el lienzo, usa la rueda para ampliar y arrastra con el botón central para mover. Alt y clic toman el color visible. Mantén **Ctrl+Z** para deshacer varios cambios y usa **Ctrl+Y** o **Ctrl+Shift+Z** para rehacerlos. La repetición sigue los ajustes del teclado de Windows y funciona también con atajos personalizados. Haz clic derecho en un color del panel **Color** para añadirlo a la paleta del proyecto.
5. Las hojas reconocidas se abren cuadro por cuadro. Selecciona una miniatura en la línea de tiempo o usa las flechas izquierda y derecha. Para reproducir o pausar, usa el botón de la línea de tiempo o **Fotograma → Reproducir / Pausar**. Pausa antes de pintar. C y V copian y pegan el cuadro de la capa activa entre celdas de igual tamaño. Se conservan también las celdas vacías para poder editarlas. En **Cuadros** puedes alternar entre detección automática, hoja completa y una cuadrícula de filas y columnas exactas. La división y los FPS de vista previa se recuerdan en los datos locales de cada textura. Terraria determina la velocidad en el juego.
6. Ctrl+S guarda el PNG compuesto y las capas editables. Pulsa la carpeta con el nombre del proyecto para volver al explorador. En el explorador, **Steam Workshop** permite abrir el paquete o Terraria en Steam. Prueba el paquete y publícalo en Workshop → Publicar paquetes de recursos. La publicación directa de una aplicación externa requiere [permisos de Steamworks](https://partner.steamgames.com/doc/features/workshop/implementation).


## Actualizaciones de Windows

Al arrancar, TerraSprite comprueba en segundo plano la última revisión de su rama en GitHub. El icono de descarga aparece después de **Vista** cuando hay una revisión posterior con su ejecutable publicado. Guarda o cierra los cambios pendientes y pulsa el icono para descargar, verificar, sustituir y reiniciar la aplicación. La descarga se puede cancelar. Si falla el arranque durante la sustitución, TerraSprite intenta recuperar el archivo anterior.

El flujo `.github/workflows/windows.yml` ejecuta pruebas y compila en Windows. En la rama predeterminada publica ambos ZIP y el mismo **TerraSprite.exe** que usa el actualizador con la etiqueta `build-<SHA>`. La aplicación toma el repositorio, la rama y la revisión de `GITHUB_REPOSITORY`, `GITHUB_REF_NAME` y `GITHUB_SHA` durante la compilación. Las compilaciones locales sin esos datos buscan la rama predeterminada de [FranAdrian/TerraSprite](https://github.com/FranAdrian/TerraSprite) y pueden pasar a la primera compilación publicada para la revisión actual. Para distribuir actualizaciones hacen falta una versión pública, GitHub Actions habilitado y permiso de escritura para publicar versiones. Si no hay conexión, el editor sigue funcionando.

## Desarrollo

Usa Rust estable para Windows x64 y el SDK de Windows desde una consola de desarrollo de Visual Studio con `rc.exe` en el PATH, o Rust GNU con MinGW y `windres`. El script detecta el entorno local opcional. Cierra la aplicación antes de reemplazar el ejecutable.

```powershell
.\build.ps1
cargo test --release --locked
cargo test --release --locked -- --include-ignored --nocapture
```

Si descargaste el ZIP con código, ejecuta estos comandos desde `source/`. El script genera el EXE y ambos ZIP. Usa `.\build.ps1 -OutputDirectory target/distribution` para guardarlos en una carpeta aparte.

La segunda orden de pruebas requiere Terraria en su ubicación predeterminada de Steam. El recorrido de interfaz usa egui sin abrir ventanas, un proyecto temporal y una textura local.

Los iconos de herramientas y controles incluyen adaptaciones de [Pixelarticons 2.4.2](https://github.com/halfmage/pixelarticons), de Gerrit Halfmann. La licencia MIT está en `PIXELARTICONS-LICENSE.txt`.

## Personalizar la interfaz

En **Editar → Preferencias → Programa → Escala de la interfaz**, elige **Automática** para adaptar la interfaz al monitor o fija un porcentaje independiente de Windows. Cada paso de 50 % añade un píxel de pantalla al grosor de las letras, los iconos y los bordes. Al 100 % se usan dos píxeles y al 150 % se usan tres. Si la ventana es demasiado pequeña, TerraSprite reduce temporalmente la escala hasta que vuelva a caber. Pulsa **Guardar** para conservar el valor o **Cancelar** para recuperar el anterior.

En Editar → Iconos de la interfaz, elige un PNG de 16 × 16 y edítalo con la cuadrícula de 1 × 1. Ctrl+S actualiza la interfaz. Para recuperar el diseño incluido en el ejecutable, pulsa Restaurar original y guarda.

Ambos ZIP incluyen los PNG editables en `assets/icons` junto al ejecutable. Si la carpeta no existe, el EXE independiente usa `%LOCALAPPDATA%\TerraSprite\icons`. **Abrir carpeta** exporta los PNG que falten. Las actualizaciones automáticas sustituyen solo el ejecutable y conservan tus cambios. Los archivos de fuentes y traducciones son copias de consulta de los recursos integrados en el EXE. Si editas los iconos con otro programa, pulsa Recargar PNG. Los iconos blancos transparentes adoptan el color del tema y los multicolor conservan sus colores. Puedes personalizar el logo de Home y de la ventana con **application.png**. Los originales se integran desde src/default-icons al compilar.

Edita **TerraSpriteLogo.aseprite** en la raíz y ejecuta **.\build.ps1**. Cargo combina las capas visibles del primer fotograma y genera el PNG de 64 × 64 px para la ventana y las portadas nuevas, el icono de 16 × 16 px de Home y las siete resoluciones del ICO del ejecutable. El icono de Windows y el de Home utilizan la silueta blanca. En Home aparece un contorno de contraste si el fondo es claro. Las portadas mantienen los colores del archivo fuente. Los tamaños pequeños están ajustados a las ramas del árbol de 64 × 64. Se respetan las portadas existentes y las personalizaciones de **application.png**. Para volver a vincular el icono de Home, abre **Editar → Iconos de la interfaz → TerraSprite**, pulsa **Restaurar original** y guarda.
