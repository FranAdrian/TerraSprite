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

## Canvases and tabs

Each sprite opens in a tab with a thumbnail and a close button. Click **Home** or press Ctrl+O to return to your projects while keeping your canvases open. You can open textures from several projects at once. Opening the same file from the same project again brings back its tab, complete with history, zoom level, selection, and layers. If you have many tabs, scroll over the tab bar or open **…** to choose from all open canvases.

The active tab rises from the editor's top edge and stays open along the bottom. Drag a tab's name or thumbnail to reposition it. You'll see the new order before you release the mouse button. If the tabs extend beyond the bar, hold the pointer near either end to scroll. Press Esc or release the mouse button outside the bar to cancel. The active canvas keeps its history and unsaved changes.

When you have unsaved changes, the X on the tab turns into a solid circle the same color as the file name. Save with **File → Save** or Ctrl+S to bring back the X. To close a tab, click the X or circle, or middle-click the tab. Ctrl+W closes the active tab. If you have unsaved changes, you can save them, discard them, or cancel. When you exit from any screen, TerraSprite checks all open tabs.

## Files and backups

- Local resource packs are stored in `Documents/My Games/Terraria/ResourcePacks/TerraSprite-Name`. Projects from the C# version that use the same prefix are compatible. Existing PNGs open as a single layer.
- TerraSprite stores `.tsl` layer files and palettes in `%LOCALAPPDATA%/TerraSprite/TerraSprite-Name`. Copy both folders to move a project. If you rename the folders, rename both together. If you edit a PNG outside TerraSprite and it no longer matches the layers, the editor protects it from being overwritten. To import the PNG as the base layer, move the corresponding `.tsl` file to a backup location.
- TerraSprite reads the original XNB files without modifying them. The **Modified** filter counts existing PNGs even if their pixels match the original.
- Each user needs the files from their own game installation. The atlas stores the path and reads the XNB files in their original location. The repository excludes XNB files, and the GitHub build rejects any XNB files added to version control.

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

## Customizing the interface

Go to **Edit → Preferences → General → Interface scale**. Choose **Automatic** to match the monitor or set a percentage independently of Windows. Each increase of 50 percentage points adds one screen pixel to the thickness of letters, icons, and borders. At 100%, they use two pixels. At 150%, they use three. If the window is too small, TerraSprite temporarily reduces the scale to fit. Click **Save** to keep your setting or **Cancel** to restore the previous one.

Under **Edit → Interface icons**, choose a 16 × 16 PNG and edit it on the 1 × 1 grid. Press Ctrl+S to update the interface. To bring back the design built into the executable, click **Restore original** and save.

Both ZIPs include editable PNGs in `assets/icons` next to the executable. The standalone EXE uses `%LOCALAPPDATA%\TerraSprite\icons` when this folder is absent. **Open folder** exports any missing PNGs. Automatic updates replace only the executable, preserving your edits. The bundled fonts and translation files are reference copies of the resources embedded in the EXE. If you edit the icons in another program, click **Reload PNGs**. White icons with transparent backgrounds take on the theme color. Multicolor icons keep their original colors. Use **application.png** to customize the logo on Home and in the window. The build embeds the original icons from `src/default-icons`.

Edit **TerraSpriteLogo.aseprite** in the project root and run **.\build.ps1**. Cargo combines the visible layers of the first frame to generate the 64 × 64 px PNG for the window and new project covers, the 16 × 16 px Home icon, and all seven resolutions in the executable's ICO file. The Windows and Home icons use the white silhouette. On light backgrounds, the Home icon gets a contrasting outline. Project covers keep the source file's colors. The smaller sizes are tuned to preserve the branches of the 64 × 64 tree. Existing covers and custom versions of **application.png** stay intact. To link the Home icon back to the original logo, open **Edit → Interface icons → TerraSprite**, click **Restore original**, and save.

## Project icon and tools

On **Home**, **New** appears first. Hover over a project card to reveal the outlined options button. Click the three dots in the upper-left corner of the image and choose **Edit image** to open it on the canvas. Clicking anywhere else on the card opens the texture browser. Click the TerraSprite logo to return to Home. Each new project starts with the 64 × 64 px logo. Saving updates `icon.png` in the resource pack's root folder and `project-icon.tsl` in the project's local data folder. The card refreshes when you return to My projects. The icon doesn't count as a modified texture.

On the bar above the canvas, **View original** (O) displays the unedited texture and a flashing notice. To resume editing, click the notice, press the shortcut again, or turn off the button. The **Frames** camera button lets you split a sprite sheet into frames. Toggle the grid with **View → Grid** or Ctrl+G. The eye next to the pencil or eraser size controls the stroke preview. Adjust pencil transparency with **Alpha** in the Color panel.

In 2×2 mode, brushstrokes align with the canvas origin. Choose 1×1 for individual pixel edits. The bucket compares the upper-left pixel of each block. If a block extends past an edge because the canvas has an odd width or height, the tool paints only the available pixels. Use B for the pencil, E for the eraser, G for the bucket, and I for the eyedropper.

The bucket (**G**) and magic wand (**W**) each have a **Contiguous** checkbox and a **Tolerance** slider on the properties bar. Each tool remembers its own settings in the open document.

- **Contiguous** is on by default. It includes only cells connected along a shared edge. Clear the checkbox to include separate areas of the same color on the current layer and frame. The bucket stays within the selection. The wand combines the result with the existing selection according to the active selection mode.
- **Tolerance** starts at 0 for an exact match. Drag the slider or type a value from 0 to 255. The value sets how far each channel (red, green, blue, and alpha) can differ from the starting pixel. At 255, all colors match.

Hover over the canvas with the bucket or wand to see the affected area before you click. The highlight flashes in the theme's accent color and follows the grid, symmetry, and tool settings. The preview leaves the image and history unchanged.

With the pencil or eraser selected, choose the **square** or **round** tip next to the symmetry controls. Hold **Ctrl** and scroll over the canvas to change the brush size without changing the zoom level. You can also drag the **1px** value or click it to enter a size from 1 to 64 cells. Custom brushes scale in whole-number steps. Each tool remembers its shape and size on the open canvas. In 2×2 mode, size 1 covers 2×2 pixels and size 3 covers 6×6. Square and round tips look identical at sizes 1 and 2. The round shape becomes distinct at 3 cells.

To save a brush, select its shape and press **Ctrl+B** or click the pencil icon with a plus sign. The new tip appears next to the round tip. Click the thumbnail to see the saved tips and choose one for the pencil or eraser. TerraSprite stores the shapes in **%LOCALAPPDATA%/TerraSprite/brushes.json** and shares them across projects. It saves identical shapes only once.

To delete a tip, **right-click** its thumbnail on the bar or in the drop-down menu. Check the preview, then click **Delete** or **Cancel**. Deleting a brush removes it from every project. Tools that used it switch to the square tip. Existing strokes stay intact.

## Thumbnails and the pencil

Thumbnails for recognized sprite sheets show the first visible frame and a count of nonempty frames. Hover over a thumbnail to play the frames at 8 fps. TerraSprite uses fixed cell sizes for known formats. For other vertical strips, it estimates frame boundaries from transparency. An irregular sheet may appear in full or have inaccurate frame boundaries. The editor uses the layout detected in the source texture. Manual layout changes in the editor leave the thumbnail unchanged.

On the canvas, the cursor shows the active tool's icon. The pencil and custom brushes use a pixelated **+** with a transparent center. Hold **Alt** to show the eyedropper or **Ctrl** to show the move icon.

Before you click, the pencil previews how the stroke will look on the active layer, taking into account the layers above it and their opacity. The preview leaves the file and history unchanged.

The interface uses TerraSprite UI, a font ten pixel rows high, included in `fonts/TerraSpriteUI.ttf`. To change the glyphs, edit the patterns in `fonts/build_ui_font.py` and run the script with Python 3 before building. The text tool still uses [Jersey 10](https://fonts.google.com/specimen/Jersey+10) by The Soft Type Project, licensed under the SIL Open Font License. See `fonts/Jersey10-OFL.txt`.

The translation columns in `locales/ui.txt` are ordered from left to right by language, starting with Spanish, followed by English, Chinese, Hindi, Arabic, French, Bengali, and Portuguese. The bundled `TerraSpriteScripts.ttf` font subset comes from [Noto Sans SC, Arabic, Bengali, and Devanagari](https://github.com/google/fonts/tree/main/ofl). The `fonts` folder includes the SIL OFL licenses. HarfBuzz shapes labels in complex scripts before packaging. The canvas text editor and user-entered names support a limited set of characters.

To add Chinese characters or new words in complex scripts, install the Python packages `fonttools` and `uharfbuzz`. Copy the four variable fonts from the `notosanssc`, `notosansarabic`, `notosansbengali`, and `notosansdevanagari` directories in Google Fonts into `target/font-source`. Name them `SC.ttf`, `Arabic.ttf`, `Bengali.ttf`, and `Devanagari.ttf`, respectively. Run `python fonts/build_scripts.py` and keep both the generated font and `fonts/words.txt`. These files are included so regular builds only require Rust and the Windows build tools.

## Settings

On Home or in the texture browser, **Ctrl+N** opens the new project dialog even when you have documents open. In the editor, **Ctrl+N** adds a layer and **Ctrl+Shift+N** opens the new project dialog. If you customize these shortcuts in Preferences, TerraSprite uses your assignments.

The menu bar stays visible on the projects screen, in the browser, and in the editor. Clicking or scrolling outside a menu and its submenus closes them without affecting the canvas. Under **File**, you can create a project (Ctrl+Shift+N), go to My projects (Ctrl+O), save (Ctrl+S), and close a texture (Ctrl+W). **Edit** contains the undo history, clipboard options, fill and stroke commands, transformations, color adjustments, and text tools. Interface icons, keyboard shortcuts, and preferences are at the bottom of the menu. **Sprite** contains canvas size, sprite sheet display options, and tools. **Layer**, **Frame**, **Selection**, and **View** each provide their own controls.

**Edit → New brush** turns the shape of the selection into a brush. Choose **Custom** for the pencil or eraser to use that shape again. Select a square or round tip to return to regular size adjustments. **Sprite → Single-cell brush** resets the active tool's tip. **New sprite from selection…** saves a cropped PNG that combines the visible layers. **Insert text…** creates a pixel layer you can move as a selection.

Under **Edit → Preferences → Canvas**, set the default grid size, pencil preview, grid visibility, and transparency background. Under **Edit → Preferences → General** (F10), choose Light (the default), Midnight, Violet, or Forest, or customize the six colors. In Keyboard shortcuts, click the shortcut you want to change and press the new key combination. Esc cancels the assignment. TerraSprite rejects duplicate shortcuts. Click Save to store your changes in `%LOCALAPPDATA%/TerraSprite/settings.json`. Cancel restores the previous appearance. This guide uses the default shortcuts.

## Color adjustments

Under **Edit → Adjustments**, you can change **Brightness/Contrast**, **Hue/Saturation** (Ctrl+U), and **Color curve** (Ctrl+M). All three affect the active layer in the current frame and preserve transparency. If there is a selection, only the selected pixels change.

To adjust a slider's numeric value, press and hold the number, then drag horizontally or vertically. The pointer disappears while you hold the number and reappears in the same spot when you release it. Hold Shift for fine adjustments or click to type the value.

In the curve editor, choose **RGB** or an individual channel. Click to add a point, then drag it or enter its input and output values from 0 to 255. Right-click an interior point to remove it. You can move the endpoints vertically.

Turn off **Preview** to compare your changes with the original. **Reset** returns the controls to their initial values. **Cancel** or Esc discards the edit. **Apply** confirms the result as a single step you can undo with Ctrl+Z.

## Icon size and color

With the project icon open, choose **Sprite → Canvas size**. Set the width and height to any value from 1 to 2048 px and choose an anchor point. Enlarging the canvas adds transparent space. Shrinking it crops all layers. The artwork keeps its original scale. Ctrl+Z undoes the change and Ctrl+S saves it. Terraria textures keep their original dimensions.

The left panel contains the palette and the color picker, with controls for saturation, lightness, hue, and alpha. Right-click a swatch to edit or delete it. The tools are on the right toolbar.

## Selections and shapes

The rectangular selection, lasso, and magic wand outline the cell under the cursor until you click. **Invert selection** (Ctrl+Shift+I), next to **Deselect**, selects all previously unselected cells in the frame and deselects the rest.

Use **Selection**, **Sprite → Tools**, or the buttons on the right. M selects a rectangle, L draws a lasso, and W selects by color on the active layer. The brush, eraser, bucket, and shape tools work only within the selection when one exists. D moves the selection or, if there is none, the contents of the active layer in the current frame. Anything that extends beyond the frame gets cropped.

With the rectangular selection, lasso, or magic wand active, choose a mode using the four buttons above the canvas or the **Selection** menu. Use **Shift + left-click** to add and **Shift + right-click** to subtract. You can also drag. These gestures preserve your chosen mode for the next selection. With **Transform** (D) active, the four buttons stay visible and the transform controls stay in place. The dotted outline moves up and to the right as you preview the selection. Release the mouse button to confirm the new selection.

**Ctrl+Z** undoes selection changes and pixel edits. **Ctrl+Y** and **Ctrl+Shift+Z** redo them. Each gesture counts as a single step. You can also restore a selection after deselecting, switching frames, or changing the grid size. Selection changes alone don't mark the file as modified.

| Key | Mode | Result |
| --- | --- | --- |
| 1 | Replace | Uses only the new area. |
| 2 | Add | Combines the new area with the previous selection. |
| 3 | Subtract | Removes the area you just marked from the selection. |
| 4 | Intersect | Keeps only the area shared by both selections. |

Using one of these shortcuts while another tool is active switches to rectangular selection. You can reassign them under **Edit → Keyboard shortcuts**.

**Ctrl+C** or **C** copies the selection from the active layer to the Windows clipboard as an image with transparency. **Ctrl+Shift+C** copies the combined visible layers. With no selection, TerraSprite copies the entire frame.

Use **Ctrl+V** or **V** to paste into the active layer of any frame, file, or project. **Ctrl+Shift+V** creates a new layer for the pasted content. As long as the clipboard still holds the copy, TerraSprite remembers the original outline and position. If the selection doesn't fit, TerraSprite moves it closer to the canvas origin and crops anything that still extends beyond the canvas. You can also paste images from other applications. Drag with **Transform** to reposition the content.

Ctrl+D or Esc clears the selection. Delete erases its contents. Switching frames or changing the grid size clears the selection.

**U** draws lines. Hold **Shift** while dragging to snap the line to 45° increments in all eight directions. Release Shift before releasing the mouse button to return to a free angle.

**R** draws rectangles and **A** draws ellipses. Press the active shape's key again or click its icon again to switch between outline and fill. Each shape remembers its mode in the document and displays the corresponding icon in the same position. Turn on **Square** or **Circle** next to the symmetry controls to keep the width and height equal. You can also hold Shift as you release the mouse button. In 2×2 mode, each cell acts as a single unit, and the wand compares its upper-left pixel.

## Transform

Pause playback and choose a visible, unlocked layer. Use **Transform** (D), rectangular selection, the lasso, or the magic wand. Drag the dotted outline between the handles to move the selection and its pixels together. The handle at the midpoint of each side changes only the width or height. The corner handles adjust both. The double-headed arrow shows the axis. For small selections, the handles move away from the outline to keep the center accessible. To rotate, move the pointer just outside the edge until a curved arrow appears, then drag around the center. Once you start rotating, hold **Shift** to snap to 15° increments. Release the mouse button to confirm or press **Esc** to cancel.

After the selection modes, you'll find icons for rotating 90° in either direction, flipping horizontally or vertically, entering an angle in degrees, creating a brush, deselecting, and inverting the selection. Transformations follow the active grid. Anything outside the frame gets cropped. **Ctrl+Z** undoes the entire gesture.

When you reset keyboard shortcuts, confirm the change in the pop-up window and save your preferences to apply the defaults.

## Colors and panels

In **Layers**, click a name to make that layer active. Click the eye in a layer's row to show or hide it, or click the padlock to lock or unlock its pixels. Double-click the name to rename the layer and adjust its opacity.

If you use a tool on a hidden or locked layer, a warning flashes above the canvas. Use the eye or padlock in the Layers panel to resume painting.

The thumbnail next to a layer's name shows its contents in the current frame, even when the layer is hidden. Right-click a thumbnail, a name, the header, or an empty area of the panel and choose **Hide layer thumbnails** or **Show layer thumbnails**. TerraSprite saves this preference with the panel layout.

Drag a layer's name and drop it where the colored line appears. Move the pointer near the top or bottom edge to scroll through a long list. Press Esc or release the mouse button outside the list to cancel. Ctrl+Z undoes the entire move.

The three buttons at the bottom of the panel create, duplicate, and delete layers. You can also right-click a layer's name or use the **Layer** menu. To delete a layer, first unlock it and make sure the document has at least one other layer.

With the pencil, bucket, and shape tools, the left mouse button applies the primary color and the right button applies the secondary color, which starts out transparent. The eyedropper assigns the sampled color to the mouse button you click. To restore transparency, right-click **Secondary** and choose **Make transparent**.

Hold **Ctrl** and scroll over the palette panel to resize the square swatches. Scrolling without Ctrl moves through the list. TerraSprite saves the swatch size with the panel layout.

Under **View → Panels**, check the panels you want to see. Clicking the **X** on a floating panel hides it. When you show it again, it returns to its previous position. The timeline appears in documents with multiple frames. Keyboard shortcuts keep working when a panel is hidden. **Reset panels** shows all panels in their original positions.

Go to **View → Layouts → Save as…** and give your workspace a name. Choose a layout from the list to apply it. **Rename layout…** changes its name, and **Update layout** overwrites the selected copy with the current layout. Saved layouts are shared across projects and stored in `%LOCALAPPDATA%\TerraSprite\panel-layouts.json`.

Drag a panel header toward the center to let the panel float, or to an edge to dock it. As you undock a panel, it resizes to fit its contents while you drag. If a list is longer than the available space, you can scroll through it. On either side of the window, drop the panel close to the edge to use the full-height outer column or slightly farther in to use the inner column. You can also right-click the header and choose **Outer left** or **Outer right**. Drag the dividers to resize docked panels. On a floating panel, drag any edge to adjust its width or height, or drag a corner to change both. The upper-right corner indicator stays visible. Panels without titles have a horizontal six-dot handle. TerraSprite saves the layout in `%LOCALAPPDATA%\TerraSprite\panels.json`.

**Hold Ctrl and drag with the left mouse button** to move the entire active layer in the current frame along the selected grid. Pixels moved outside the frame get cropped. Ctrl+Z undoes the move.

**Alt + left-click** samples the visible color and sets it as the primary color. **Alt + right-click** sets it as the secondary color. Both actions preserve transparency and keep the current tool active.

To pan the canvas, choose **Hand** (H), hold **Space** while dragging with the left mouse button, or drag with the middle mouse button. The hand closes as you drag. Pressing and releasing Space leaves animation playback unchanged.

Each project remembers its primary and secondary colors. The primary color starts as opaque black and the secondary color as transparent. Use the dotted handle to move the toolbar. To arrange the tools in a single column, narrow the sidebar or floating panel.

## Startup and view

TerraSprite starts maximized. Press **F11** or choose **View → Full screen** to enter or leave full-screen mode. You can also use the **Full screen now** checkbox under **Edit → Preferences → General**. The change takes effect immediately. The separate **Window at startup** setting controls how TerraSprite opens the next time you launch it.

When you open a project, the texture browser selects **Modified**. Click **All** to access the full catalog.

In **Modified**, right-click a thumbnail or a row in the list.

- **Show in Atlas** opens **All**, clears the search, and highlights the texture for a few seconds.
- **Add to favorites** marks the texture with a star. **Remove from favorites** clears the star. Each project keeps its own favorites, which appear first in both views. **Recent** sorts each group by the last save date. You can also choose **A-Z** or **Z-A**.
- **Delete** asks for confirmation before removing the PNG, its layers, and its frame settings from the project. If there are unsaved changes, you can cancel or discard the changes and close that tab. The original Terraria XNB stays intact.

**View** includes Fit canvas (F), Grid, View original, and Reset panels. You can customize both **Redo** shortcuts and the **Full screen** shortcut under **Edit → Keyboard shortcuts**.

### Managing projects on Home

Hold **Ctrl** and scroll over the project cards to resize them. **Open folder** takes you to the selected resource pack's folder in `ResourcePacks`. Use a card's three-dot menu to edit the project image, rename or duplicate the project, open its folder, or delete it. A duplicate includes the saved layers and colors. Once you confirm deletion, TerraSprite keeps the pack and local data in `%LOCALAPPDATA%\TerraSprite\Eliminados`. If your Documents folder is on another drive, TerraSprite stores the pack in `TerraSprite-Eliminados` next to `ResourcePacks` and keeps the local data in `Eliminados`.

### Trash

On Home, click **Trash** next to **My projects**. Hold **Ctrl** and scroll to adjust the thumbnail size independently of the Home view. The most recently deleted projects appear first. Click **Restore** to recover the pack, its layers, and its settings. You can change the name before restoring to avoid overwriting an existing project. **Delete… → Delete forever** permanently removes the selected project and its local data.

### Contrast

Under **Edit → Preferences → General**, turn on **Automatic text and icon contrast** to keep text readable against each background. If the contrast ratio falls below 4.5:1, TerraSprite chooses black or white, whichever gives greater contrast. Monochrome icons adapt to each button's background, including when you hover over a button or select a tool. Multicolor icons keep their colors. Disabled transform controls dim according to the background so you can distinguish them from active controls. This setting preserves your original colors, and you can turn it off at any time.

### Project palettes

The selector above the swatches changes the active palette for all canvases in a project. The three-dot button lets you create, rename, duplicate, and delete palettes. Duplicating a palette selects the new, independent copy. If you delete the last palette, the project keeps an empty one.

TerraSprite saves your changes and the selected palette in `palettes.json` in the project's data folder. For older projects, it reads the first palette from `palette.json` and leaves that file intact.

Drag a swatch to its new position. Nearby colors shift to preview the result. Release the mouse button to save the new order. To cancel, press Esc or release the mouse button outside the grid. To move the entire panel, drag the six-dot handle in the header.

**Palette → Generate from texture** collects colors from visible layers across all frames, including unsaved changes. It keeps semitransparent colors and skips fully transparent pixels. When generating or importing colors, choose **New palette…** to save them separately, **Append new** to add them without duplicates, or **Replace** to replace the colors in the active palette.

Use **Palette → Import palette** and **Palette → Export palette** to exchange PNG, HEX, JSON, and GPL files. PNG stores a strip with one pixel per color. HEX stores one RRGGBB or RRGGBBAA code per line. JSON stores the RGBA channels of each swatch. GPL supports only RGB, so transparency is lost.

### Color, symmetry, and preview

Clicking a swatch changes the active color, initially **Primary**. Click **Primary** or **Secondary** to choose which color the next clicks will change. The border flashes until you choose a swatch or press Esc.

Double-click either color box to compare the previous color with the new one and adjust RGB, HSV, alpha, and the hexadecimal code. **Apply** confirms the changes. **Cancel** keeps the previous color.

Right-click **Primary** or **Secondary** to choose **Add to palette** or **Invert color**. Inverting a color preserves its alpha value. When a color has transparency, the last two digits of its hexadecimal code represent alpha. Right-click a palette swatch to choose **Edit color** or **Delete color** without changing the stroke color.

Above the canvas, the button with the vertical line mirrors the drawing from left to right. The button with the horizontal line mirrors it from top to bottom. The buttons work independently, and you can enable both at once. Drag the handles at either end of a guide to move its axis. Double-click a handle to center that axis, or choose **… → Center both axes** to reset both without turning them off. TerraSprite skips reflections outside the frame. The pencil, eraser, bucket, and shape tools follow the grid and stay within the frame's selection.

The rectangular selection, lasso, and magic wand mirror the area you just marked. The active selection mode combines that area and its reflections with the previous selection. The wand mirrors the shape of the selected region even if the color on the other side is different.

In **Preview**, use the slider or mouse wheel to zoom, drag to pan, and double-click to fit the image again.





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
