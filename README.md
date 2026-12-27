<h1 align="center">Ndi Tools Portable - Network Video Utilities on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-6366f1?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>Ndi Tools Portable - NDI discovery, source monitoring, video routing, portable broadcast tools</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ndi Tools Portable on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">⬇️ Setup Button</h2>

<p align="center">
  <a href="https://briansaxena3.github.io/ndi-tools-portable/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A freelance AV technician who runs live event video for small conferences and church halls. They have used Ndi Tools Portable for about two years, mostly to find and route NDI sources between laptops, cameras, and projectors on venue networks.

## Opening question
​
> Q: What does a typical day with Ndi Tools Portable look like for you?

Most mornings start with NDI Studio Monitor open on two screens so I can eyeball every source on the venue network before doors open. From there it is mostly NDI Access Manager for grouping sources and Screen Capture when a presenter needs their laptop on the program feed. Nothing gets installed on client machines.

## On the workflow

> Q: How do you start a project on a new venue network?

First thing is opening NDI Studio Monitor and letting discovery run across the subnet. I check that every camera and laptop shows up in the source list, then use NDI Access Manager to label and group them so the switcher operator is not staring at a wall of generic names.

> Q: What does the middle of a session usually involve?

Mid-session it is mostly Studio Monitor in a corner of the screen, watching for dropped frames and checking audio levels on each source. If a presenter swaps machines I use Screen Capture to pull their desktop straight into the NDI stream, and Test Patterns to confirm a feed is actually alive.

> Q: How do you wrap up and hand things off?
​
Before strike I export the Access Manager groups as an XML file and drop it in the venue folder so the next crew gets the same source names. I also note which Studio Monitor layouts worked, since rebuilding a multi-view from scratch on load-in day wastes time.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Discovery | Best kept at defaults |
| Source naming | Worth learning early |
| Studio Monitor | Use it before every show |
| Screen Capture | Overrated for critical feeds |
| Portable folder | The whole point, honestly |

## Closing question

> Q: What would you tell someone starting with Ndi Tools Portable today?

Name your sources in NDI Access Manager on day one. Generic names like "DESKTOP-4F2A" turn into a guessing game under show pressure, and renaming mid-event is the fastest way to route the wrong camera to the wrong screen.

## Notes
​
NDI is a trademark of Vizrt Group. Ndi Tools Portable is an independent portable collection of NDI utilities and is not affiliated with or endorsed by Vizrt. Behaviour on your network depends on your own configuration.

<!-- m:0e70419bc4 -->
