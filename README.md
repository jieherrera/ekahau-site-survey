<h1 align="center">Ekahau Site Survey - Wi-Fi Planning and Heatmap Tool for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-f59e0b?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Ekahau Site Survey - Wi-Fi site survey, heatmap analysis, AP placement</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ekahau Site Survey on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Click to Install</h2>

<p align="center">
  <a href="https://jieherrera.github.io/ekahau-site-survey/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Ekahau Site Survey

Ekahau Site Survey is a Windows desktop application from Ekahau for planning, surveying, and validating Wi-Fi networks. It combines predictive design, on-site heatmap collection, AP placement, and spectrum analysis for wireless deployment teams.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or higher |
| RAM | 8 GB | 16 GB or more |
| GPU / Network | Integrated GPU, one supported Wi-Fi adapter | Discrete GPU, adapter with monitor-mode support |
| Storage | 10 GB free space | 20 GB SSD free space |
| Survey hardware | Any laptop with a supported adapter | Dedicated survey kit with calibrated adapter |

## Recipes

### Recipe 1: Create a predictive design from a floor plan

Set up a new project and generate an estimated coverage map before stepping on site.

1. Open Ekahau Site Survey and choose **File > New Project**, then name it and pick a save location.
2. Import the building floor plan as an image or CAD file via **Project > Add Floor Plan** and set the drawing scale with the scale tool.
3. Draw wall types over the plan using the **Walls** palette so attenuation is modeled correctly.
4. Place access points from the **AP** toolbar, then run **Predict** to generate the first heatmap.

**Gotcha:** A wrong floor plan scale skews every predicted signal level, so re-check scale against a known distance before adding walls.

### Recipe 2: Import a floor plan and calibrate its scale

Load building drawings and align them to real-world dimensions accurately.

1. Use **Project > Add Floor Plan** and select the PDF, PNG, or DWG file.
2. Select the **Scale** tool and click two points with a known real distance.
3. Enter that distance in the dialog and confirm the units (meters or feet).
4. Reposition the plan on the grid and save the project.

**Gotcha:** Very large PDF plans can import at low resolution, so export a raster copy if wall tracing looks blurry.
​
### Recipe 3: Perform a passive site survey and collect a heatmap

Walk the floor with a laptop to capture real signal coverage and produce a live heatmap.

1. Connect the supported survey adapter and open your project to the correct floor.
2. Choose **Survey** mode and click **Start** to begin recording.
3. Walk slowly along planned paths so sampling density stays even.
4. Click **Stop**, then open the **Heatmaps** view and switch between RSSI, SNR, and channel overlap.
5. Save the survey by naming the track and keeping it attached to the floor.

**Gotcha:** Walking too fast leaves sparse sampling gaps that look like coverage holes, so keep a steady pace and retrace dense areas.

### Recipe 4: Adjust AP placement to fix a coverage gap

Relocate or add access points in the predictive model to close dead zones.

1. Open the **Predict** view and enable the RSSI heatmap at your target threshold.
2. Drag an existing AP icon to a new position or add one from the **AP** palette.
3. Set the AP model and transmit power in the **AP properties** panel.
4. Re-run **Predict** and compare the result to the threshold legend.

**Gotcha:** Moving an AP can over-saturate a neighboring zone, so check the second and third AP on the same channel before saving the layout.

### Recipe 5: Run a spectrum analysis to find interference

Scan the RF environment for non-Wi-Fi interferers affecting channels in use.

1. Connect a spectrum-capable adapter and open **Spectrum Analysis** from the toolbar.
2. Select the band (2.4 GHz or 5 GHz) and start the live scan.
3. Watch the waterfall and duty-cycle charts while moving near suspect devices.
4. Export the scan as a recording and attach it to the project notes.

**Gotcha:** Some adapters need a separate driver mode for spectrum capture, so verify the adapter appears as spectrum-capable before walking the floor.

### Recipe 6: Export survey results and reports for stakeholders

Package heatmaps, AP lists, and findings into a shareable report.

1. Open **Reports** and pick the report template that matches the audience.
2. Choose which floors, heatmap types, and AP tables to include.
3. Set the output format (PDF or HTML) and destination folder.
4. Generate the report and review heatmap legends before sending.

**Gotcha:** Reports inherit the currently visible heatmap threshold, so set the threshold you want displayed before generating.

## FAQ

### How do I switch between predictive and measured heatmaps?

Predictive maps come from the **Predict** view using modeled APs, while measured maps come from survey tracks. Toggle the layer in the Heatmaps panel; both can coexist per floor.

### Which Wi-Fi adapters work for surveying in Ekahau Site Survey?

Ekahau maintains a supported adapter list, and some models require specific drivers. Check the adapter is recognized under survey settings before starting a walk.

### Can I import CAD floor plans directly?

Yes. DWG and other CAD formats import through **Project > Add Floor Plan**, but you still need to set scale and trace walls for accurate predictions.

### How do I move a project to another machine?

Copy the entire project folder, including floor plans and survey files, then reopen the .esx project file on the target machine. Keep relative paths intact.

## Notes

Ekahau Site Survey is a commercial product of Ekahau, now part of Ziff Davis. Windows, CAD formats, and adapter names are trademarks of their respective owners. Feature availability and hardware support depend on the licensed edition and adapter firmware.

<!-- m:b6f25cb925 -->

