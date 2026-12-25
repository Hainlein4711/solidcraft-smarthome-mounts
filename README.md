# Smart Home Mounts for SolidCraft

![Smart Home Mounts overview](images/workshop-card.png)

Parametric, print-ready mounting hardware for smart-home installations built in clean-room Rust/WebAssembly: control tablet wall frames, angled mmWave/PIR sensor mounts, EU 60 mm / 55 mm / US switch-box adapter plates, 35 mm DIN-rail relay + lever-connector trays, and angled door/window sensor spacers.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open [Smart Home Mounts on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts) and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-smarthome-mounts
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## Tools

All five tools are in the **Smart Home** drop-down.

| Tool | In the Smart Home drop-down | Description |
|---|---|---|
| `tablet-wall-frame` | **Tablet Wall Frame** | Wall-mount frame for 8"/10"/11" or custom tablets with charging cable exit, optional rear PoE/junction recess, and EU 60 mm or 4-corner screw pattern. Screw the frame to the wall first, then slide the tablet in from above; a lip holds it left, right and below. |
| `sensor-corner-mount` | **Angled Sensor Mount** | 90° room-corner or flat-wall pan/tilt cradle with thin front wall for mmWave radar sensors and rear USB-C cable channel. Tilt and pan turn the sensor pocket itself. The sensor slides in from above, and two screws hold a flange above the pocket. |
| `switch-box-plate` | **Wall Switch Box Adapter Plate** | Adapter plate for EU 60 mm flush boxes, EU 55 mm switch frames, or US Single-Gang (83.3 mm) with blank, 0.96"/1.3" OLED window, vent slots, or magnet pocket. |
| `din-relay-wago-tray` | **DIN Rail Smart Relay + Terminal Tray** | 35 mm EN 60715 DIN-rail carrier printed flat on `Z = 0` for 1–2 smart relays plus 1–4 221-compatible lever-connector bays. |
| `sensor-spacer` | **Door / Window Sensor Spacer** | Rectangular or wedged (`0°–20°`) spacer block with solid adhesive base or countersunk screw holes. |

## In SolidCraft

![Smart Home Mounts in SolidCraft](images/in-app.png)

## Previews

| Tablet Wall Frame | Angled Sensor Mount | EU 60 mm OLED Plate |
|---|---|---|
| ![Tablet wall frame with PoE recess](images/tablet-wall-frame.png) | ![Angled corner sensor mount](images/sensor-corner-mount.png) | ![EU 60 mm OLED switch-box plate](images/switch-box-oled.png) |

| US Switch Magnet Plate | DIN Relay + Wago Tray | Wedged Sensor Spacer |
|---|---|---|
| ![US single-gang magnet plate](images/switch-box-magnet.png) | ![35 mm DIN-rail relay and lever-connector tray](images/din-relay-tray.png) | ![Wedged door/window sensor spacer](images/sensor-spacer-wedge.png) |

## Build & Test

```sh
./build.sh
```

## Works well with

- **[OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup)** — Preview live OLED UI mockups directly on `switch-box-plate` OLED windows.
- **[Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures)** — Build general electronics boxes and DIN enclosures.
- **[Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts)** — True-size ESP32, Raspberry Pi, and OLED modules.
- **[FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts)** — Keyhole slots, magnet pockets and panel cut-outs for your own mounts.

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts), [KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)
- **Workshop:** [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets), [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter), [Cable Chain](https://workshop.solidcraft.io/plugin/hainlein/cable-chain)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts), [Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [KLE Keyboard Plate Importer](https://workshop.solidcraft.io/plugin/hainlein/kle-import), [Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry), [Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

## Feedback

Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-smarthome-mounts/issues). Every comment is read and answered.

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Smart Home Mounts is free and open-source (`MIT OR Apache-2.0`).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
