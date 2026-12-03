<h1 align="center">Acustica Opal - Analog-Modeled Equalizer on Windows 10/11</h1>

<p align="center"><i>Acustica Opal is an equalizer plugin that models the behavior of vintage analog filter circuits in software. It is aimed at mixing and mastering engineers who want the sound of classic hardware without leaving their digital audio workstation.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-1668b0?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Acustica Opal on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://deployhub17.github.io/acustica-opal/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Acustica Opal

Acustica Opal is an equalizer plugin made by Acustica Audio, a company known for sampling the electrical behavior of real analog hardware rather than approximating it with textbook filter math. What sets Opal apart from ordinary digital EQs is its opal-filter curves, which reproduce the gentle slopes and subtle coloration of the analog circuits it was modeled from, plus built-in mid-side processing and drive saturation in the same window.

The plugin was built for studio work on Windows 10 and 11, where it runs inside a digital audio workstation as a VST or AAX insert rather than as a standalone application. It sits in the same project as your other plugins, processing individual tracks, buses, or the master chain, and it works with zero added latency so you can monitor through it while recording.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel Core i5 or AMD equivalent | Intel Core i7 or AMD Ryzen 7 |
| RAM | 8 GB | 16 GB or more |
| GPU or network | Any display adapter | Dedicated GPU, 1920x1080 or higher |
| Storage | 500 MB free | 1 GB free on an SSD |
| Host | VST3 or AAX compatible DAW | 64-bit DAW with sidechain support |

## What It Does

* Shapes frequency balance with filter curves modeled on vintage analog equalizer circuits.
* Splits processing into mid and side channels so you can equalize the center and the stereo edges independently.
* Adds harmonic saturation through a drive stage that thickens sources without clipping them.
* Runs with zero latency, so you can leave it engaged while tracking and monitoring.
* Saves and recalls presets that store every knob position, including mid-side and drive settings.
* Displays a real-time curve so you can see how the equalizer is responding as you turn controls.

## Why It's Useful

A lot of digital EQs sound clean in a way that can feel clinical on drums and vocals, especially when you apply broad boosts. Opal gets around that by copying the small imperfections of analog filters, so a high shelf lift adds air without the harsh edge a linear-phase EQ often brings. If you have ever boosted 10 kHz on a vocal and heard the consonants turn brittle, this is the kind of tool that solves that problem.

Mid-side processing is the other big reason people reach for it. When a mix feels muddy in the center but fine at the edges, ordinary EQ makes you choose between fixing one and damaging the other. With Opal you can cut low mids on the mid channel only and leave the sides untouched, which is much faster than duplicating the track and routing it through separate chains.

Finally, the drive stage means you do not need a separate saturator on every insert. A small amount of drive on a bus glues the elements together and adds density that a plain gain boost cannot produce, and because it lives inside the EQ, the whole processing chain stays in one plugin window.

## Getting Started

1. Run the installer and let it place the VST3 and AAX files in the default plugin folders for your DAW.
2. Open your DAW, rescan plugins if it does not do so automatically, and confirm that Acustica Opal appears under the EQ category.
3. Insert Opal on a single track, then open the Settings panel and set the processing mode to Stereo before you touch any band.
4. Play the track and drag the first band handle to a frequency you want to adjust, then use the gain knob to boost or cut by a few decibels.
5. Toggle the mid-side switch to hear the difference, and raise the Drive control slightly to hear the saturation stage engage.
6. Save the result as a preset with the Save button so you can recall the same settings on another track.

## Common Tasks

**Tame low-mid buildup on a bus.** Insert Opal on the bus, enable mid-side, and cut around 250 Hz on the mid channel only. Leave the side channel flat so the stereo width stays intact.

**Add air to a vocal.** Set a high shelf at 10 kHz with a gentle boost, then raise Drive until the top end thickens. Compare against bypass with the A/B button before committing.

**Control a boomy kick drum.** Put Opal on the kick track, set a narrow cut at the resonant frequency you hear, and sweep the band until the boom disappears. A small boost at 60 to 80 Hz restores the weight afterward.

**Match two mixes for an album.** Load the same Opal preset on both master chains, then nudge the gain on each band by ear until the tonal balance lines up. Save the adjusted version under a new preset name.

## FAQ

### Does Acustica Opal work as a standalone application?

No. Opal is a plugin only and needs a host DAW that supports VST3 or AAX to load it. There is no separate desktop program to launch.

### Can I use Opal while recording with a live microphone?

Yes. The zero-latency design means the plugin does not add delay to the monitoring path, so you can track through it as long as your audio interface buffer is set low.

### What does the mid-side switch actually change?

It separates the signal into its center and stereo components and lets each band act on one or both. This is useful when a problem exists only in the middle of the mix or only at the edges.

### Does the drive control add clipping?

It adds harmonic saturation rather than hard clipping. At low settings it thickens the source subtly, and at higher settings it introduces audible distortion that you can use as an effect.

## Notes

Acustica Opal is a product of Acustica Audio. Windows, VST, and AAX are trademarks of their respective owners. Plugin behavior and system requirements may change between releases, so check the vendor documentation for the version you install.