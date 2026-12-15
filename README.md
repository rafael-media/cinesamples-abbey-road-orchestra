<h1 align="center">Cinesamples Abbey Road Orchestra - Scoring Stage Virtual Instrument for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-1f6feb?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><i>Cinesamples Abbey Road Orchestra - Abbey Road scoring stage, virtual instrument library, film composition samples, orchestral VST plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Cinesamples Abbey Road Orchestra on Windows, reference page banner" width="100%"></p>

<h2 align="center">Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://rafael-media.github.io/cinesamples-abbey-road-orchestra/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release
​
* Added articulation switching between legato and staccato patches inside the articulation panel without reloading the instrument.
* Fixed a memory leak that occurred when unloading the full strings section and re-adding it in the same session.
* Improved sample streaming performance on slow 7200 RPM drives by increasing the preload buffer from 32 MB to 48 MB for large microphone positions.
* Changed the default install path for sample content from the user profile folder to the drive root, with a migration prompt on first launch.
* Removed the legacy 32-bit standalone host, leaving the VST3 and AAX plugin formats as the only Windows targets.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | Articulation panel switching, preload buffer bump, install path change |
| 2025.11 | 2025-11-04 | New cello legato patches, fixed mixer recall, faster library scan |
| 2025.8 | 2025-08-21 | Dynamic expression curve editor, VST3 input fixes, reduced load time |
| 2025.5 | 2025-05-13 | Close mic position for brass, corrected stereo image, note-off handling |
| 2025.2 | 2025-02-27 | Section balance sliders, sample content repair tool, installer cleanup |
​
## Core features
​
* Reproduces the natural acoustic of the Abbey Road scoring stage across strings, brass, woodwinds, and percussion sections.
* Ships multiple microphone positions per section, including close, mid, and hall pairs with independent level and pan.
* Supports legato, sustains, staccato, and measured tremolo articulations with velocity-based dynamic crossfades.
* Loads as VST3 and AAX plugins on 64-bit Windows 10 and Windows 11 hosts.
* Includes a built-in mixer page with section balance, reverb send, and microphone blend controls.
* Streams large sample sets from disk using a configurable preload buffer per drive type.
* Offers an articulation panel for switching patches mid-session without reloading the instrument.
* Provides a content repair tool for verifying and re-downloading individual sample files.

## Migration from previous versions

Version 2026.2 changes the default sample content location from the user profile folder to the drive root, and it drops the 32-bit standalone host. Projects saved against the 32-bit standalone cannot be opened in the new version, so they need to be re-saved in a VST3 or AAX host before upgrading. Existing settings files keep their names, but the mixer preset format now stores microphone blend data in a separate block.
​
Before upgrading, back up the contents of your Cinesamples settings folder and export any custom mixer presets through the mixer page menu. After installing 2026.2, run the content repair tool and point it at your existing sample folder so it can relink without re-downloading. Then reopen each saved project, confirm the articulation states loaded correctly, and re-save it once in the new format.

## FAQ

### Do the microphone positions still line up after the mixer format change?
Saved projects recall the same close, mid, and hall levels they were built with, but the positions are now stored per section rather than per instrument. Open the mixer page and confirm blend levels after the first load of an older project.

### Why does the instrument ask for a sample location after updating?
The default content path moved to the drive root in 2026.2. On first launch the library scans the old location, and if it finds content there it offers to relink or move it. Choose relink to keep files where they are.

### Can I keep using 32-bit hosts with the new release?
No. The 32-bit standalone host was removed in 2026.2. Re-save any projects that depend on it from a 64-bit VST3 or AAX host before upgrading.

### Does the articulation panel change affect existing MIDI?
No. Articulation changes are recorded as part of the plugin state, not as MIDI messages, so previously sequenced parts play back with the patches they were saved with.

## Notes

Abbey Road Studios is a trademark of Abbey Road Studios Ltd. Cinesamples is a trademark of Cinesamples, Inc. This page is a community reference for product release history and is not affiliated with or endorsed by Cinesamples or Abbey Road Studios.

<!-- m:b96f16ca71 -->
