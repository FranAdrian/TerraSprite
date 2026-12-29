# TerraSprite 0.2 · Rust para Windows x64

Descarga **TerraSprite.exe** de [GitHub Releases](https://github.com/FranAdrian/TerraSprite/releases) cuando haya una compilación publicada o compílalo con las instrucciones de desarrollo. Colócalo en una carpeta con permiso de escritura y ábrelo. El ejecutable incluye la interfaz, los iconos, las fuentes y los idiomas. Los proyectos y las preferencias se crean en tu perfil de Windows. La versión Rust usa egui y OpenGL. Lee los XNB de Windows v5 Texture2D RGBA directamente con un descompresor LZX en Rust. No requiere XNA ni .NET.

La interfaz se inicia en inglés. En **Edit → Preferences → Language** elige inglés, chino simplificado, hindi, español, árabe estándar, francés, bengalí o portugués. Pulsa **Guardar** para conservar el idioma o **Cancelar** para descartar la vista previa.

## Flujo

1. En **Mis proyectos**, abre un paquete de TerraSprite o pulsa **Nuevo proyecto**. El nombre y el autor se incluyen en pack.json.
2. En el explorador abre **Crear Atlas** (**Create Atlas** en inglés). Con **Detectar automáticamente** se buscan las bibliotecas de Steam registradas, las rutas habituales de Steam y GOG y varias carpetas locales de juegos. Con **Seleccionar manualmente…** elige la carpeta de Terraria, **Content** o **Images**. Se comprueba que exista `Item_1.xnb`, se recuerda la ruta local y se abre el catálogo. Para cambiar de instalación vuelve a **Crear Atlas**. Al volver a abrir un proyecto se muestra **Modificadas**. Pulsa **Todas** para ver el catálogo, cambia entre cuadrícula y lista con los botones de cuadrados y líneas y ordena por nombre con **A-Z** o **Z-A**. El buscador de la derecha admite nombres y carpetas. Las miniaturas se crean bajo demanda.
3. Selecciona una textura. Añade una capa transparente con **Capa → Nueva capa** o Ctrl+N. La capa superior se dibuja encima. Se usa composición normal. **Ver original** muestra el XNB sin permitir pintar sobre él.
4. En el explorador, usa **Ctrl + rueda** sobre las texturas para ajustar el tamaño de las miniaturas en cuadrícula o lista. En el lienzo, usa la rueda para ampliar y arrastra con el botón central para mover. Alt y clic toman el color visible. Mantén **Ctrl+Z** para deshacer varios cambios y usa **Ctrl+Y** o **Ctrl+Shift+Z** para rehacerlos. La repetición sigue los ajustes del teclado de Windows y funciona también con atajos personalizados. Haz clic derecho en un color del panel **Color** para añadirlo a la paleta del proyecto.
5. Las hojas reconocidas se abren cuadro por cuadro. Selecciona una miniatura en la línea de tiempo o usa las flechas izquierda y derecha. Para reproducir o pausar, usa el botón de la línea de tiempo o **Fotograma → Reproducir / Pausar**. Pausa antes de pintar. C y V copian y pegan el cuadro de la capa activa entre celdas de igual tamaño. Se conservan también las celdas vacías para poder editarlas. En **Cuadros** puedes alternar entre detección automática, hoja completa y una cuadrícula de filas y columnas exactas. La división y los FPS de vista previa se recuerdan en los datos locales de cada textura. Terraria determina la velocidad en el juego.
6. Ctrl+S guarda el PNG compuesto y las capas editables. Pulsa la carpeta con el nombre del proyecto para volver al explorador. En el explorador, **Steam Workshop** permite abrir el paquete o Terraria en Steam. Prueba el paquete y publícalo en Workshop → Publicar paquetes de recursos. La publicación directa de una aplicación externa requiere [permisos de Steamworks](https://partner.steamgames.com/doc/features/workshop/implementation).

## Lienzos y pestañas

Cada sprite se abre en una pestaña con miniatura y botón de cierre. Pulsa **Home** o Ctrl+O para ir a tus proyectos con los lienzos abiertos. Puedes abrir texturas de varios proyectos. Elegir de nuevo el mismo archivo del mismo proyecto recupera su pestaña, con su historial, zoom, selección y capas. Si hay muchas pestañas, usa la rueda sobre la barra o abre **…** para elegir entre todos los lienzos.

La pestaña activa se levanta desde el borde del editor y queda abierta por abajo. Arrastra el nombre o la miniatura de una pestaña para cambiar su posición. Verás el nuevo orden antes de soltarla. Si hay más documentos de los que caben, mantén el puntero junto a un extremo de la barra para desplazarte. Pulsa Esc o suelta fuera de la barra para cancelar. El lienzo activo conserva su historial y los cambios pendientes.

Cuando hay cambios sin guardar, la X de la pestaña se convierte en un círculo relleno del mismo color que el nombre del archivo. Al guardar con **Archivo → Guardar** o Ctrl+S, vuelve a aparecer la X. Para cerrar una pestaña, pulsa la X o el círculo, o haz clic con el botón central. Ctrl+W cierra la pestaña activa. Si hay cambios pendientes, puedes guardarlos, descartarlos o cancelar el cierre. Al salir desde cualquier pantalla, TerraSprite revisa todas las pestañas.

## Archivos y copias de seguridad

- Paquetes locales en Documentos/My Games/Terraria/ResourcePacks/TerraSprite-Nombre. Compatible con los proyectos de la versión C# que usan el mismo prefijo. Los PNG anteriores se abren como una capa.
- Capas .tsl y paletas en %LOCALAPPDATA%/TerraSprite/TerraSprite-Nombre. Copia ambas carpetas para trasladar un proyecto. No cambies el nombre de una sola carpeta. Si modificas un PNG fuera del programa y diverge de las capas, el editor evita sobrescribirlo. Mueve el .tsl correspondiente a una copia de seguridad para importar el PNG como base.
- Los originales XNB solo se leen. El filtro cuenta los PNG existentes, incluso si los píxeles coinciden con el original.
- Cada usuario debe disponer de los archivos de su instalación del juego. El atlas guarda la ruta y lee los XNB en su ubicación original. El repositorio excluye los XNB y la compilación de GitHub rechaza cualquier XNB añadido al control de versiones.

## Actualizaciones de Windows

Al arrancar, TerraSprite comprueba en segundo plano la última revisión de su rama en GitHub. El icono de descarga aparece después de **Vista** cuando hay una revisión posterior con su ejecutable publicado. Guarda o cierra los cambios pendientes y pulsa el icono para descargar, verificar, sustituir y reiniciar la aplicación. La descarga se puede cancelar. Si falla el arranque durante la sustitución, TerraSprite intenta recuperar el archivo anterior.

El flujo `.github/workflows/windows.yml` ejecuta pruebas y compila en Windows. En la rama predeterminada publica **TerraSprite.exe** con la etiqueta `build-<SHA>`. La aplicación toma el repositorio, la rama y la revisión de `GITHUB_REPOSITORY`, `GITHUB_REF_NAME` y `GITHUB_SHA` durante la compilación. Las compilaciones locales sin esos datos buscan la rama predeterminada de [FranAdrian/TerraSprite](https://github.com/FranAdrian/TerraSprite) y pueden pasar a la primera compilación publicada para la revisión actual. Para distribuir actualizaciones hacen falta una versión pública, GitHub Actions habilitado y permiso de escritura para publicar versiones. Si no hay conexión, el editor sigue funcionando.

## Desarrollo

Usa Rust estable para Windows x64 y el SDK de Windows desde una consola de desarrollo de Visual Studio con `rc.exe` en el PATH, o Rust GNU con MinGW y `windres`. El script detecta el entorno local opcional. Cierra la aplicación antes de reemplazar el ejecutable.

```powershell
.\build.ps1
cargo test --release --locked
cargo test --release --locked -- --include-ignored --nocapture
```

La segunda orden de pruebas requiere Terraria en su ubicación predeterminada de Steam. El recorrido de interfaz usa egui sin abrir ventanas, un proyecto temporal y una textura local.

Los iconos de herramientas y controles incluyen adaptaciones de [Pixelarticons 2.4.2](https://github.com/halfmage/pixelarticons), de Gerrit Halfmann. La licencia MIT está en `PIXELARTICONS-LICENSE.txt`.

## Personalizar la interfaz

En **Editar → Preferencias → Programa → Escala de la interfaz**, elige **Automática** para adaptar la interfaz al monitor o fija un porcentaje independiente de Windows. Cada paso de 50 % añade un píxel de pantalla al grosor de las letras, los iconos y los bordes. Al 100 % se usan dos píxeles y al 150 % se usan tres. Si la ventana es demasiado pequeña, TerraSprite reduce temporalmente la escala hasta que vuelva a caber. Pulsa **Guardar** para conservar el valor o **Cancelar** para recuperar el anterior.

En Editar → Iconos de la interfaz, elige un PNG de 16 × 16 y edítalo con la cuadrícula de 1 × 1. Ctrl+S actualiza la interfaz. Para recuperar el diseño incluido en el ejecutable, pulsa Restaurar original y guarda.

Los iconos editados se guardan en `%LOCALAPPDATA%\TerraSprite\icons`. **Abrir carpeta** exporta los PNG que falten. Si ya existe `assets/icons` junto al ejecutable se mantiene esa ubicación para conservar las personalizaciones anteriores. Si los cambias con otro editor, pulsa Recargar PNG. Los iconos blancos transparentes adoptan el color del tema y los multicolor conservan sus colores. Puedes personalizar el logo de Home y de la ventana con **application.png**. Los originales se integran desde src/default-icons al compilar.

Edita **TerraSpriteLogo.aseprite** en la raíz y ejecuta **.\build.ps1**. Cargo combina las capas visibles del primer fotograma y genera el PNG de 64 × 64 px para la ventana y las portadas nuevas, el icono de 16 × 16 px de Home y las siete resoluciones del ICO del ejecutable. El icono de Windows y el de Home utilizan la silueta blanca. En Home aparece un contorno de contraste si el fondo es claro. Las portadas mantienen los colores del archivo fuente. Los tamaños pequeños están ajustados a las ramas del árbol de 64 × 64. Se respetan las portadas existentes y las personalizaciones de **application.png**. Para volver a vincular el icono de Home, abre **Editar → Iconos de la interfaz → TerraSprite**, pulsa **Restaurar original** y guarda.

## Icono y herramientas

En **Home**, **Nuevo** ocupa el primer lugar. Pasa el ratón sobre la tarjeta de un proyecto para ver el botón de opciones con contorno. Pulsa los tres puntos de la esquina superior izquierda de la imagen y elige **Editar imagen** para abrirla en el lienzo. El resto de la tarjeta abre el explorador. Pulsa el logo de TerraSprite para volver a Home. Cada proyecto nuevo usa inicialmente el logo de 64 × 64 px. Guardar actualiza icon.png en la raíz del paquete y project-icon.tsl en la carpeta de datos locales del proyecto. La tarjeta se actualiza al volver a Mis proyectos. El icono no cuenta como textura modificada.

En la barra sobre el lienzo, **Ver original** (O) muestra la textura sin editar y un aviso intermitente. Para volver a editar, pulsa el aviso, repite el atajo o desactiva el botón. La cámara **Fotogramas** permite dividir una hoja de sprites. La rejilla se activa en **Vista → Rejilla** o con Ctrl+G. El ojo junto al tamaño del lápiz o borrador controla la vista previa del trazo. Ajusta la transparencia del lápiz en **Alfa** dentro del panel de color.

El modo 2×2 alinea las pinceladas con el origen del lienzo. Para retoques individuales selecciona 1×1. El relleno compara la esquina superior izquierda de cada bloque. En los bordes impares solo se pintan los píxeles disponibles. Usa B para lápiz, E para borrador, G para relleno e I para gotero.

La cubeta **G** y la varita mágica **W** tienen una casilla **Contiguo** y un deslizador de **Tolerancia** en la barra de propiedades. Cada herramienta conserva sus ajustes por separado en el documento abierto.

- **Contiguo** empieza marcado. Solo se incluyen las celdas que se tocan por un lado. Desmárcalo para incluir las zonas separadas del mismo color en la capa y el fotograma actuales. La cubeta respeta la selección y la varita combina el resultado según el modo de selección.
- **Tolerancia** empieza en 0 para una coincidencia exacta. Arrastra el deslizador o escribe un valor de 0 a 255. Cada canal de rojo, verde, azul y transparencia puede diferir del punto de partida hasta esa cantidad. Con 255 se aceptan todos los colores.

Pasa la cubeta o la varita sobre el lienzo para ver el área afectada antes del clic. El resaltado parpadea con el color del tema y respeta la cuadrícula, la simetría y los ajustes de la herramienta. La vista previa deja intactos la imagen y el historial.

Con el lápiz o el borrador, elige la punta **cuadrada** o **circular** junto a la simetría. Con el puntero sobre el lienzo, usa **Ctrl + rueda** para aumentar o reducir el tamaño sin cambiar el zoom. También puedes arrastrar el valor **1px** o hacer clic para escribir de 1 a 64 celdas. En los pinceles personalizados se ajusta la escala en pasos enteros. Cada herramienta recuerda su forma y tamaño en el lienzo abierto. En modo 2×2, el tamaño 1 cubre 2×2 píxeles y el tamaño 3 abarca 6×6. Las puntas de 1 y 2 celdas tienen la misma silueta en ambas formas. El círculo se distingue a partir de 3 celdas.

Para guardar un pincel, selecciona su forma y pulsa **Ctrl+B** o el icono del lápiz con un signo más. La punta aparecerá junto a la circular. Pulsa la miniatura para desplegar las puntas guardadas y elige una para el lápiz o el borrador. TerraSprite guarda las formas en **%LOCALAPPDATA%/TerraSprite/brushes.json** y las comparte entre proyectos. Las formas idénticas se guardan una sola vez.

Para borrar una punta, haz **clic derecho** en su miniatura de la barra o del desplegable. Comprueba la vista previa y pulsa **Eliminar** o **Cancelar**. Al borrar un pincel se retira de todos los proyectos y las herramientas que lo usaban pasan a la punta cuadrada. Los trazos ya pintados se conservan.

## Miniaturas y lápiz

Las hojas detectadas muestran el primer cuadro visible y un indicador con la cantidad de cuadros no vacíos. Pasa el ratón para reproducirlos a 8 fps. Los formatos conocidos usan tamaños de celda fijos. Para otras tiras verticales se estiman las divisiones por la transparencia. Una hoja irregular puede aparecer completa o con divisiones imprecisas. El editor usa el diseño detectado en la textura de origen. Los ajustes manuales del editor no cambian la miniatura.

Sobre el lienzo, el cursor usa el icono de la herramienta activa. El lápiz y los pinceles personalizados usan un **+** pixelado con el centro transparente. Al mantener **Alt** aparece el cuentagotas y con **Ctrl** aparece el icono de mover.

El lápiz muestra el resultado de pintar sobre la capa activa antes del clic, respetando las capas superiores y su opacidad. La vista previa no modifica el archivo ni el historial.

La interfaz usa TerraSprite UI, una fuente de diez filas de píxeles incluida en `fonts/TerraSpriteUI.ttf`. Para modificar los glifos puedes editar los patrones de `fonts/build_ui_font.py` y ejecutar ese archivo con Python 3 antes de compilar. La herramienta de texto conserva [Jersey 10](https://fonts.google.com/specimen/Jersey+10) de The Soft Type Project, bajo SIL Open Font License. Consulta `fonts/Jersey10-OFL.txt`.

Las traducciones se guardan en `locales/ui.txt` en el orden español, inglés, chino, hindi, árabe, francés, bengalí y portugués. El subconjunto incluido `TerraSpriteScripts.ttf` se genera a partir de [Noto Sans SC, Arabic, Bengali y Devanagari](https://github.com/google/fonts/tree/main/ofl) con las licencias SIL OFL incluidas en `fonts`. Las etiquetas complejas se componen con HarfBuzz antes de empaquetarlas. El editor de texto del lienzo y los nombres introducidos por el usuario tienen cobertura de caracteres limitada.

Para añadir caracteres chinos o palabras nuevas en escrituras complejas, instala `fonttools` y `uharfbuzz` en Python. Coloca las cuatro fuentes variables de los directorios `notosanssc`, `notosansarabic`, `notosansbengali` y `notosansdevanagari` de Google Fonts en `target/font-source` como `SC.ttf`, `Arabic.ttf`, `Bengali.ttf` y `Devanagari.ttf`. Ejecuta `python fonts/build_scripts.py` y conserva tanto la fuente generada como `fonts/words.txt`. Estos archivos están incluidos para que las compilaciones normales solo necesiten Rust y las herramientas de Windows.

## Configuración

En Home o en el explorador de texturas, **Ctrl+N** abre el diálogo de nuevo proyecto aunque haya documentos abiertos. En el editor, **Ctrl+N** añade una capa y **Ctrl+Mayús+N** abre el diálogo de nuevo proyecto. Si personalizas estos atajos en Preferencias, se respetan tus asignaciones.

La barra de menús permanece visible en proyectos, explorador y editor. Un clic o un giro de rueda fuera del menú y sus submenús los cierra sin actuar sobre el lienzo. En **Archivo** puedes crear un proyecto (Ctrl+Mayús+N), ir a Mis proyectos (Ctrl+O), guardar (Ctrl+S) y cerrar una textura (Ctrl+W). **Editar** agrupa el historial, las opciones de portapapeles, relleno y contorno, las transformaciones, los ajustes de color y el texto. Al final están los iconos de la interfaz, los atajos y las preferencias. **Sprite** reúne el tamaño del lienzo, la visualización de hojas y las herramientas. **Capa**, **Fotograma**, **Selección** y **Vista** dan acceso a sus respectivos controles.

**Editar → Nuevo pincel** usa la forma de la selección como pincel. Puedes recuperar esa forma con **Personalizado** en el lápiz o en el borrador. Elige una punta cuadrada o circular para volver a ajustar el tamaño. **Sprite → Pincel de una celda** restablece la punta de la herramienta activa. **Nuevo sprite de la selección…** guarda un PNG recortado con la combinación de las capas visibles. **Insertar texto…** crea una capa de píxeles que se puede mover como selección.

En **Editar → Preferencias → Lienzo** configura la cuadrícula predeterminada, la vista previa del lápiz, la rejilla y el fondo de transparencia. En **Editar → Preferencias → Programa** (F10) elige Claro (predeterminado), Azul noche, Violeta o Bosque, o modifica los seis colores. En Atajos de teclado pulsa el atajo que quieras cambiar y usa la nueva combinación. Escape cancela la captura y los duplicados se rechazan. Guarda para conservar los cambios en %LOCALAPPDATA%/TerraSprite/settings.json. Cancelar restaura la apariencia anterior. Los atajos indicados en este documento son los predeterminados.

## Ajustes de color

En **Editar → Ajustes** puedes cambiar **Brillo/Contraste**, **Tono/Saturación** (Ctrl+U) y **Curva de color** (Ctrl+M). Los tres afectan a la capa activa en el fotograma actual y conservan la transparencia. Si hay una selección, solo se modifican los píxeles seleccionados.

Para ajustar el número de un deslizador, mantén pulsado su valor y arrastra horizontal o verticalmente. El puntero se oculta mientras mantienes pulsado el número y reaparece en el mismo punto al soltarlo. Mantén Shift para hacer ajustes finos o haz clic para escribir el valor.

En la curva, elige **RGB** o un canal individual. Haz clic para añadir un punto, arrástralo o escribe sus valores de entrada y salida entre 0 y 255. El clic derecho quita puntos interiores. Los extremos se pueden mover verticalmente.

Desactiva **Vista previa** para comparar con el original. **Restablecer** pone los controles en sus valores iniciales. **Cancelar** o Esc descartan la edición. **Aplicar** confirma el resultado en un único paso que puedes deshacer con Ctrl+Z.

## Tamaño del icono y color

Con el icono abierto, usa **Sprite → Tamaño del lienzo** para elegir ancho y alto entre 1 y 2048 px y un anclaje. Se amplía con transparencia o se recortan todas las capas sin escalar el dibujo. Ctrl+Z deshace y Ctrl+S guarda. Las texturas de Terraria conservan su tamaño original.

El panel izquierdo reúne la paleta y el selector de saturación, luminosidad, tono y alfa. El clic derecho sobre una muestra permite modificarla o eliminarla. Las herramientas están en la barra derecha.

## Selecciones y formas

El rectángulo de selección, el lazo y la varita marcan la celda bajo el cursor hasta que haces clic. **Invertir selección** (Ctrl+Shift+I), junto a **Deseleccionar**, cambia las celdas seleccionadas por las demás del fotograma.

Usa **Selección**, **Sprite → Herramientas** o los botones de la derecha. M selecciona un rectángulo, L dibuja un lazo y W selecciona por color en la capa activa. El pincel, el borrador, el relleno y las formas quedan limitados a la selección. D mueve la selección o, si no hay ninguna, el contenido de la capa en el cuadro actual. Lo que salga del cuadro se recorta.

Con el rectángulo, el lazo o la varita mágica, elige un modo en los cuatro botones sobre el lienzo o en el menú **Selección**. Usa **Shift + clic izquierdo** para añadir y **Shift + clic derecho** para restar. También puedes arrastrar. Estos gestos conservan el modo elegido para la siguiente selección. Con **Transformar** (D), los cuatro botones siguen visibles y los controles de transformación permanecen en su sitio. El contorno punteado se mueve hacia arriba y hacia la derecha mientras previsualizas la selección. Al soltar se confirma la nueva selección.

**Ctrl+Z** deshace los cambios de selección y las ediciones de píxeles. **Ctrl+Y** y **Ctrl+Shift+Z** permiten rehacerlos. Cada gesto cuenta una sola vez. También puedes recuperar una selección después de quitarla, cambiar de fotograma o modificar la cuadrícula. Cambiar solo la selección no marca el archivo como modificado.

| Tecla | Modo | Resultado |
| --- | --- | --- |
| 1 | Reemplazar | Usa solo la zona nueva. |
| 2 | Añadir | Une la zona nueva con la selección anterior. |
| 3 | Sustraer | Quita de la selección la zona que acabas de marcar. |
| 4 | Intersecar | Conserva solo la parte común a las dos zonas. |

Si usas uno de estos atajos desde otra herramienta, se activa la selección rectangular. Puedes reasignarlos en **Editar → Atajos de teclado**.

**Ctrl+C** o **C** copia la selección de la capa activa al portapapeles de Windows como imagen con transparencia. **Ctrl+Shift+C** copia la combinación de las capas visibles. Sin selección se copia el fotograma completo.

Usa **Ctrl+V** o **V** para pegar en la capa activa de cualquier fotograma, archivo o proyecto. **Ctrl+Shift+V** crea una capa para lo pegado. Mientras el portapapeles conserve la copia, TerraSprite recuerda el contorno y la posición originales. Si no cabe, acerca la selección al origen y recorta lo que exceda el lienzo. También puedes pegar imágenes de otras aplicaciones. Arrastra con **Transformar** para recolocar el contenido.

Ctrl+D o Esc quitan la selección y Supr borra su contenido. Cambiar de cuadro o de tamaño de rejilla quita la selección.

**U** traza líneas. Mantén **Shift** al arrastrar para ajustar el trazo en pasos de 45° en las ocho direcciones. Suelta Shift para volver al ángulo libre antes de confirmar con el ratón.

**R** traza rectángulos y **A** elipses. Repite la tecla de la forma activa o vuelve a pulsar su icono para alternar entre contorno y relleno. Cada forma conserva su modo en el documento y muestra el icono correspondiente en la misma posición. Activa **Cuadrado** o **Círculo** junto a la simetría para mantener el mismo ancho y alto. También puedes mantener Shift al soltar. En modo 2×2 cada celda se trata como una unidad y la varita compara el píxel superior izquierdo.

## Transformar

En una capa visible y desbloqueada, pausa la reproducción y usa **Transformar** (D), selección rectangular, lazo o varita mágica. Arrastra el contorno punteado entre los tiradores para mover la selección con sus píxeles. El tirador central de cada lado cambia solo el ancho o el alto y los de las esquinas ajustan ambos. La flecha de dos puntas indica el eje. Si la selección es pequeña, los tiradores se separan del contorno para dejar libre el centro. Para girar, sitúa el puntero justo fuera del borde hasta ver la flecha curva y arrastra alrededor del centro. Una vez iniciado el giro, mantén **Shift** para usar pasos de 15°. Suelta el ratón para confirmar o pulsa **Esc** para cancelar.

Tras los modos de selección encontrarás los iconos de giro de 90° en ambos sentidos, volteo horizontal y vertical, ángulo en grados, crear pincel, quitar selección e invertir selección. Las transformaciones respetan la rejilla activa. Lo que salga del fotograma se recorta. **Ctrl+Z** deshace el gesto completo.

Al restablecer los atajos, confirma en la ventana emergente y guarda las preferencias para aplicar los valores predeterminados.

## Colores y paneles

En **Capas**, pulsa un nombre para elegir la capa activa. El ojo muestra u oculta la capa de su fila y el candado bloquea o desbloquea sus píxeles. Haz doble clic en el nombre para cambiarlo y ajustar la opacidad.

Al usar una herramienta sobre una capa oculta o bloqueada, un aviso parpadea encima del lienzo. Usa el ojo o el candado del panel de capas para volver a pintar.

La miniatura junto al nombre muestra el contenido de esa capa en el fotograma actual, incluso cuando está oculta. Haz clic derecho en la miniatura, el nombre, la cabecera o el espacio vacío del panel para **Ocultar miniaturas de capas** o **Mostrar miniaturas de capas**. Esta preferencia se guarda junto con la distribución de paneles.

Arrastra el nombre y suelta en la posición que indica la línea de color. Acerca el puntero al borde superior o inferior para desplazar una lista larga. Pulsa Esc o suelta fuera de la lista para cancelar. Ctrl+Z deshace el movimiento completo.

Los tres botones al pie del panel crean, duplican y eliminan capas. También puedes usar el clic derecho sobre un nombre o el menú **Capa**. Para eliminar una capa debe estar desbloqueada y el documento debe tener al menos otra capa.

Con el lápiz, el relleno y las formas, el botón izquierdo aplica el color principal y el derecho aplica el secundario, inicialmente transparente. El gotero asigna el color al botón que pulses. Para recuperar la transparencia, haz clic derecho en **Secundario** y elige **Volver transparente**.

Sobre el panel de la paleta, usa **Ctrl + rueda** para cambiar el tamaño de las muestras cuadradas. La rueda sola desplaza la lista. El tamaño se guarda con la distribución de paneles.

En **Vista → Paneles** marca los paneles que quieras ver. La **X** de un panel flotante lo oculta y al reactivarlo recupera su posición. La línea de tiempo aparece en documentos con varios fotogramas. Los atajos siguen funcionando con el panel oculto. **Restablecer paneles** vuelve a mostrar todos los paneles en su posición inicial.

En **Vista → Distribuciones → Guardar como…** dale un nombre a tu espacio de trabajo. Elige una distribución de la lista para aplicarla. **Renombrar distribución…** cambia su nombre y **Actualizar distribución** reemplaza la copia elegida por la distribución actual. Las copias se comparten entre proyectos y se guardan en `%LOCALAPPDATA%\TerraSprite\panel-layouts.json`.

Arrastra una cabecera al centro para dejar el panel flotante o a un borde para anclarlo. Al desanclarlo, el panel ajusta su tamaño al contenido durante el arrastre. Si la lista supera el espacio disponible, puedes desplazarte por ella. En ambos laterales, suelta junto al borde para usar la columna exterior de altura completa o un poco más adentro para usar la columna interior. También puedes elegir **Exterior izquierda** o **Exterior derecha** con el clic derecho en la cabecera. Arrastra los separadores de los paneles anclados. En los flotantes, arrastra cualquier lado para ajustar el ancho o el alto, o una esquina para cambiar ambas dimensiones. El indicador de la esquina superior derecha siempre está visible. Los paneles sin título tienen un asa horizontal de seis puntos. La distribución se guarda en `%LOCALAPPDATA%\TerraSprite\panels.json`.

**Ctrl + arrastrar con el botón izquierdo** mueve la capa activa completa en el fotograma actual, con la cuadrícula elegida. Los píxeles que salen del fotograma se recortan. Ctrl+Z deshace el movimiento.

**Alt + clic izquierdo** toma el color visible como principal. **Alt + clic derecho** lo asigna al secundario. Ambos conservan la transparencia y la herramienta activa.

Para desplazar el lienzo elige **Mano** (H), mantén **Espacio** mientras arrastras con el botón izquierdo o arrastra con el botón central. La mano se cierra durante el arrastre. Pulsar y soltar Espacio mantiene el estado de reproducción de la animación.

Cada proyecto recuerda sus colores principal y secundario. Empiezan en negro opaco y transparente. La barra de herramientas se mueve desde el asa de puntos. Para dejar una sola columna, reduce el ancho de la barra lateral o del panel flotante.

## Inicio y vista

TerraSprite se inicia maximizada. Pulsa **F11** o elige **Vista → Pantalla completa** para entrar y salir de pantalla completa. También puedes usar la casilla **Pantalla completa ahora** en **Editar → Preferencias → Programa**. El cambio es inmediato. La opción **Ventana al iniciar TerraSprite** permite elegir por separado cómo se abrirá el programa la próxima vez.

Al abrir un proyecto, el explorador selecciona **Modificadas**. Pulsa **Todas** para acceder al catálogo completo.

En **Modificadas**, haz clic derecho en una miniatura o en una fila de la lista.

- **Ver en Atlas** abre **Todas**, limpia la búsqueda y resalta la textura durante unos segundos.
- **Añadir a favoritos** marca la textura con una estrella. **Quitar de favoritos** retira la marca. Cada proyecto conserva sus favoritos, que aparecen primero en ambas vistas. **Recientes** ordena cada grupo por la fecha del último guardado. También puedes elegir **A-Z** o **Z-A**.
- **Eliminar** pide confirmación antes de quitar el PNG, sus capas y los ajustes de fotogramas del proyecto. Si hay cambios sin guardar, el aviso permite cancelar o descartarlos y cerrar esa pestaña. El XNB original de Terraria se conserva.

**Vista** reúne Ajustar al lienzo (F), Rejilla, Ver original y Restablecer paneles. Los dos atajos de **Rehacer** y el de **Pantalla completa** se pueden personalizar en **Editar → Atajos de teclado**.

### Gestionar proyectos en Home

Usa **Ctrl + rueda** sobre las tarjetas para cambiar el tamaño. **Abrir carpeta** lleva a la carpeta del paquete seleccionado en `ResourcePacks`. Usa el menú de tres puntos de una tarjeta para editar la imagen, renombrar el proyecto, duplicarlo, abrir su carpeta o eliminarlo. La copia incluye las capas y los colores guardados. Tras confirmar la eliminación, el paquete y los datos locales se conservan en `%LOCALAPPDATA%\TerraSprite\Eliminados`. Si Documentos está en otra unidad, el paquete se guarda en `TerraSprite-Eliminados` junto a ResourcePacks y los datos locales permanecen en Eliminados.

### Papelera

En Home, pulsa **Papelera** junto a **Mis proyectos**. Usa **Ctrl + rueda** para ajustar las miniaturas por separado. Se muestran primero los proyectos eliminados más recientemente. Pulsa **Restaurar** para recuperar el paquete, sus capas y ajustes. Puedes cambiar el nombre antes de restaurar para evitar sobrescribir un proyecto existente. **Eliminar… → Eliminar para siempre** borra definitivamente el proyecto seleccionado y sus datos locales.

### Contraste

En **Editar → Preferencias → Programa**, activa **Contraste automático de texto e iconos** para mantener el texto legible sobre cada fondo. Si la relación de contraste es inferior a 4,5:1 se usa blanco o negro, el que dé mayor contraste. Los iconos monocromos se ajustan al fondo de cada botón, también al pasar el ratón o seleccionar una herramienta. Los iconos multicolor conservan sus colores. Los controles de transformación desactivados se atenúan según el fondo para distinguirlos de los activos. El ajuste conserva tus colores originales y se puede desactivar.

### Paletas del proyecto

El selector encima de las muestras cambia la paleta activa para todos los lienzos de un proyecto. El botón de tres puntos permite crear, renombrar, duplicar y eliminar paletas. Al duplicar, queda seleccionada una copia independiente. Al eliminar la última, el proyecto conserva una paleta vacía.

Los cambios y la paleta seleccionada se guardan en `palettes.json` dentro de la carpeta de datos del proyecto. Los proyectos antiguos toman la primera paleta de `palette.json` y conservan ese archivo intacto.

Arrastra una muestra hasta su nueva posición. Los colores vecinos se desplazan para mostrar el resultado y el orden se guarda al soltar. Para cancelar, pulsa Esc o suelta fuera de la cuadrícula. Para mover el panel completo, arrastra el asa de seis puntos de la cabecera.

**Paleta → Generar desde la textura** recoge los colores de las capas visibles de todos los fotogramas, incluidos los cambios sin guardar. Conserva los tonos semitransparentes y omite los píxeles completamente transparentes. Tanto al generar como al importar, puedes elegir **Nueva paleta…** para guardarlos por separado, **Añadir nuevos** para evitar duplicados o **Reemplazar** para sustituir los colores de la paleta activa.

En **Paleta → Importar paleta** y **Paleta → Exportar paleta** puedes intercambiar archivos PNG, HEX, JSON y GPL. PNG guarda una tira de un píxel por color, HEX guarda un código RRGGBB o RRGGBBAA por línea y JSON guarda los canales RGBA de cada muestra. GPL solo admite RGB y pierde la transparencia.

### Color, simetría y vista previa

Cada clic en una muestra cambia el color activo. Al principio es **Principal**. Pulsa **Principal** o **Secundario** para cambiar el destino de los siguientes clics. El borde parpadea hasta elegir una muestra o pulsar Esc.

Haz doble clic en cualquiera de los dos recuadros para comparar el color anterior con el nuevo y ajustar RGB, HSV, alfa y el código hexadecimal. **Aplicar** confirma los cambios y **Cancelar** conserva el color anterior.

El clic derecho en **Principal** o **Secundario** ofrece **Añadir a la paleta** e **Invertir color**. La inversión conserva el alfa. Los dos últimos dígitos del código hexadecimal indican el alfa cuando hay transparencia. En la paleta, el clic derecho permite **Modificar color** o **Eliminar color** sin cambiar el color del trazo.

Sobre el lienzo, el botón con la línea vertical refleja de izquierda a derecha y el de la línea horizontal refleja de arriba abajo. Los botones son independientes y se pueden activar a la vez. Arrastra los tiradores de los extremos de cada guía para mover el eje. Haz doble clic en un tirador para centrar ese eje o usa **… → Centrar ambos ejes** para restablecerlos sin desactivarlos. Los reflejos que quedan fuera del fotograma se omiten. El lápiz, el borrador, el relleno y las formas respetan la cuadrícula y la selección del fotograma.

La selección rectangular, el lazo y la varita mágica reflejan la zona que acabas de marcar. Los modos de selección combinan esa zona y sus reflejos con la selección anterior. La varita refleja la forma de la región elegida, incluso si el otro lado tiene un color distinto.

En **Vista previa** usa el deslizador o la rueda para ampliar, arrastra para desplazar y haz doble clic para volver al ajuste inicial.
