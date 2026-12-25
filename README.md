# Reference Parts for SolidCraft

![Reference Parts overview](images/workshop-card.png)

Design enclosures, mounts and pockets around the real thing: Reference Parts places true-size placeholder bodies of common electronics in your design — single-board computers and microcontroller boards with their mounting holes and connector keep-outs, axial fans, battery cells and packs, display modules and NEMA stepper motors. Every body is named like `Raspberry Pi 5 (reference, do not print)`, so nobody prints it by mistake. Built as exact native geometry in clean-room Rust/WebAssembly.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open [Reference Parts on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/reference-parts) and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-reference-parts
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## Tools

All five tools are in the **Reference Parts** drop-down. Each new part is placed 10 mm to the right of everything already in the design, lying flat on `Z = 0` (exceptions are named below), and the reply lists the mounting-hole positions in model coordinates, ready for standoffs or screw holes.

| Tool | In the Reference Parts drop-down | Description |
|---|---|---|
| `board` | **Electronics board** | A board's PCB at its published size and thickness, with the corner radius where the drawing has one, the mounting holes as real holes, and the main connectors (USB, HDMI, Ethernet, audio, pin headers as one block) as keep-out blocks. Presets: Raspberry Pi 5, Raspberry Pi 4 Model B, Raspberry Pi Zero 2 W, Raspberry Pi Pico, Arduino Uno R3, Arduino Nano, ESP32-DevKitC V4 (all reference models). `keepout_clearance` (`0`–`5 mm`) grows every connector block on all free sides; `components` off leaves the bare PCB. |
| `fan` | **Axial fan** | A square fan frame, `40`, `50`, `60`, `70`, `80`, `92`, `120` or `140 mm`, in the thicknesses each size is sold in (`10`/`15`/`20`/`25`/`38 mm`), with the standard mounting-hole pattern and hole size and the blade circle cut through. `hub` adds a solid, blade-free hub held by two struts. |
| `battery` | **Battery or pack** | `18650`, `21700`, `14500` (AA size), `AAA` with their positive terminal nub, `CR2032` and `CR2025` coin cells, and the `9 V` block with both snap terminals. `count` (`1`–`24`) cells in a `row` or a `grid` (`columns`, `0` = as square as possible) with a gap of `spacing` between them; cylindrical cells and the 9 V block stand up or lie with the positive terminal towards `+X`. Each cell is its own body. |
| `display` | **Display module** | 0.96" I2C OLED module, 1.3" OLED module, 16x2 and 20x4 character LCD modules and the 2.8" SPI TFT module: PCB with its holes and the glass or bezel block, the viewing area as a shallow 0.3 mm recess. |
| `stepper` | **Stepper motor** | NEMA 14, 17 and 23 motors standing on their back face, shaft up: square body with chamfered corners, pilot boss, shaft (standard `5`, `5`, `6.35 mm` per size, or `5`/`6.35`/`8 mm`) with an optional D-flat, the four mounting holes (tapped holes as blind holes, NEMA 23 through the flange). `body_length` and `shaft_length` (`0` = standard for the size). |

### Using a reference part

- Build the enclosure or mount around the body, then cut the openings it needs where the connector blocks sit.
- [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit)'s `fit-pocket` tool cuts a pocket shaped like a reference body (with your clearance) out of a holder, for example a battery holder from a pack, or a recess for a display.
- Delete or hide the reference bodies before you export for printing. Reference Parts never changes an existing part, so there is nothing to re-run when you edit your design; if you need another size, run the tool again and delete the old body.

### Where the dimensions come from

- **Raspberry Pi 5, 4 Model B, Zero 2 W and Pico:** board size, corner radius, mounting holes and connector centre lines from Raspberry Pi Ltd's published mechanical drawings. Hole diameter on the Zero 2 W drawing and PCB thicknesses of the Pi 4, Pi 5 and Zero 2 W are not on the drawings: the model uses 2.7 mm holes (as on the Pi 5 drawing), 1.6 mm (Pi 4, Pi 5) and 1.4 mm (Zero 2 W).
- **Arduino Uno R3 and Nano:** board outline and the four mounting holes from the board outline drawings in Arduino's datasheets. The Uno is drawn as its 68.58 × 53.34 mm bounding rectangle: the cut corners of the real outline are not modelled (the envelope is larger, never smaller).
- **ESP32-DevKitC V4:** 48.2 × 27.9 mm PCB and 54.4 mm overall length with the module from Espressif's board dimensions drawing; the board has no mounting holes.
- **Connector blocks:** the drawings give each connector's centre line and sometimes its height, not its full outline. The blocks are **conservative envelopes** around the real connectors: widths are a little larger than the connector bodies and overhangs past the board edge are rounded up (USB-B and the barrel jack on the Uno are scaled from the outline drawing). Use them as keep-out volumes, not as exact shapes, and check a fit against your own board before you print a tight enclosure. Small parts (buttons, FPC connectors, the microSD slot, ICSP headers, LEDs) are not drawn.
- **Pin headers:** the Pi boards show their 40-pin header on top (8.5 mm, as fitted; the Zero 2 W is sold with and without one). On the Pico, Nano and ESP32-DevKitC the header rows point **down below `Z = 0`** (8.5 mm), as on a breadboard.
- **Fans:** common industry hole spacing (32, 40, 50, 60, 71.5, 82.5, 105, 124.5 mm), holes 3.4 mm (40 mm fans) and 4.3 mm (all others); the blade circle is a little smaller than the frame. The frame is drawn as a solid square block with rounded-off details left out.
- **Batteries:** largest sizes of the cell standards (for example AA: Ø14.5 × 50.5 mm, CR2032: Ø20 × 3.2 mm, 9 V block: 26.5 × 17.5 × 48.5 mm with terminals 12.7 mm apart), so a holder designed around them fits every cell in tolerance. 18650 (Ø18.5 × 65 mm) and 21700 (Ø21.2 × 70 mm) are unprotected cells; protected cells are a few millimetres longer.
- **Display modules:** these modules are sold by many makers with small differences. The sizes are typical values (for example the 16x2 LCD: 80 × 36 mm PCB, holes 75 × 31 mm apart, 66 × 16 mm viewing area); measure your own module before a tight fit. Parts on the back of the PCB (pin headers, I2C backpacks, SD slot) are not drawn.
- **NEMA steppers:** face 35.2 / 42.3 / 56.4 mm, hole spacing 26 / 31 / 47.14 mm, pilot Ø22 / 22 / 38.1 mm. Body lengths vary by model: set `body_length` to your motor's.

## In SolidCraft

![Reference Parts in SolidCraft](images/in-app.png)

## Previews

| Raspberry Pi 5 | Arduino Uno R3 | 120 mm fan |
|---|---|---|
| ![Raspberry Pi 5 with connector blocks](images/board-rpi-5.png) | ![Arduino Uno R3](images/board-uno-r3.png) | ![120 x 25 mm fan with hub](images/fan-120.png) |

| 2 × 3 18650 pack | 16x2 LCD module | NEMA 17 stepper |
|---|---|---|
| ![Six 18650 cells in a 2 by 3 grid](images/battery-18650-pack.png) | ![16x2 character LCD module](images/display-lcd-1602.png) | ![NEMA 17 stepper with D-flat shaft](images/stepper-nema-17.png) |

## Build & Test

```sh
./build.sh
```

`build.sh` runs the unit tests, builds the component, checks the package and runs its test cases (`reference-parts/tests`). `node scripts/check-docs.mjs` checks this README against the plugin, `node scripts/check-dialogs.mjs reference-parts` checks that SolidCraft can draw every dialog.

## Works well with

- **[KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import)** — Import custom `.kicad_pcb` boards alongside standard dev boards, fans, and displays.
- **[Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures)** — Generate screw, snap-fit, sliding-lid, or DIN-rail cases sized around your parts.
- **[Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker)** — Build 10-inch or 19-inch homelab carriers and panels for Raspberry Pi and SBCs.
- **[FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts)** — Add panel cutouts, bearing seats, and PCB snap clips directly onto your housings.
- **[Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)** — Guards, filters and duct adapters for the fans.

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts), [Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)
- **Workshop:** [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets), [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter), [Cable Chain](https://workshop.solidcraft.io/plugin/hainlein/cable-chain)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts), [Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [KLE Keyboard Plate Importer](https://workshop.solidcraft.io/plugin/hainlein/kle-import), [Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry), [Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

## Feedback

Missing a board, a fan size or a display you use, or found a dimension that does not match your part? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/reference-parts) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-reference-parts/issues). Every comment is read and answered.

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Reference Parts is free and open-source (`MIT OR Apache-2.0`). If it saves you time or helps with your projects, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`). Product names are used only to say which part a reference model matches; Reference Parts is not affiliated with their makers.
