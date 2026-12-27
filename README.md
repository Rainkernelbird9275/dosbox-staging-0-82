<h1 align="center">Dosbox Staging 0 82 - DOS Game Emulator for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2563eb?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Dosbox Staging 0 82, DOS game emulation, 486 era PC hardware, retro sound and graphics</i></p>

<p align="center"><img src="./assets/cover.png" alt="Dosbox Staging 0 82 on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Install on Windows 10/11</h2>

<p align="center">
  <a href="https://rainkernelbird9275.github.io/dosbox-staging-0-82/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A retro software archivist who has used Dosbox Staging 0 82 for about three years, mostly capturing screenshots and save states from early 1990s DOS titles for a preservation catalogue, with occasional side work testing old shareware disks.

## Opening question

> Q: What does a normal day with Dosbox Staging 0 82 actually look like for you?
​
Most mornings I mount a capture folder, launch a game through the built-in launcher, and take screenshots with the capture hotkey. The thing I lean on daily is the per-game config file, because each title gets its own cycles and mixer settings without me touching anything global.

## On the workflow

> Q: How do you start a new project in Dosbox Staging 0 82?

I create a folder for the title, drop the game files in, then write a small config file that points the `[autoexec]` section at the right mount and directory. After that I set the output mode once, usually `texture` for period-correct pixels, and save it as the game's own profile.

> Q: What happens in the middle of a long working session?

A lot of cycle tweaking. I nudge `cycles` up or down in the session with the hotkeys until the game's timing feels right, and I check the mixer panel to make sure the MIDI and Sound Blaster output are balanced. If a game misbehaves, I toggle the built-in frame limiter rather than restarting.

> Q: How do you wrap up and deliver the results?

I save a save state with the state hotkey, copy screenshots out of the capture folder, and export the working config alongside the output so whoever picks it up later gets the same cycles and mixer values. The log file gets archived too, mostly for the ROM and version trail.
​
## Hot takes

| Topic | Hot take |
|---|---|
| Cycles | set per game, never global |
| Save states | worth learning early |
| MIDI sound | overrated in 2024 |
| Pixel shaders | best kept at defaults |
| Game bundles | one config per title, always |

## Closing question

> Q: What would you tell someone starting with Dosbox Staging 0 82 today?

Adopt per-game config files from day one and never rely on the global defaults, because a single cycles value will never suit more than one title. Also set the capture directory early, before the first session, so screenshots land where you expect them.

## Notes

DOSBox Staging is an open source project, and DOSBox is a trademark of its respective owners. Windows is a trademark of Microsoft Corporation. Version 0.82 behavior may differ from other releases.

<!-- m:c01f9c7347 -->
