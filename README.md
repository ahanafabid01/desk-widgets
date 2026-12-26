<div align="center">

# Desk Widgets

**A desktop clock with 360 designs and a light, private widgets panel that can take the place of the one in Windows.**

[![Build](https://github.com/ahanafabid01/desk-widgets/actions/workflows/build.yml/badge.svg)](https://github.com/ahanafabid01/desk-widgets/actions/workflows/build.yml)
[![Release](https://img.shields.io/github/v/release/ahanafabid01/desk-widgets)](https://github.com/ahanafabid01/desk-widgets/releases/latest)

[**Download the latest version**](https://github.com/ahanafabid01/desk-widgets/releases/latest) · [Changelog](CHANGELOG.md) · [Report a problem](https://github.com/ahanafabid01/desk-widgets/issues)

![The window with every clock design, next to a live preview and all options](docs/images/designs.png)

</div>

## Features

- **Desktop clock:** 360 designs in 13 kinds, from plain digits to a moon base. Change colours, font, animation and transparency. Drag it anywhere,
  stretch it by its edges, lock it in place or keep it on top.
- **Calendar:** any month, with weeks that start on your region's first day.
- **Weather:** now, the next 24 hours and five days, for any city.
- **This PC:** CPU, memory, free space and battery.
- **To do and Notes:** saved as plain text files on your PC.
- **Your choice:** show, hide and reorder widgets.
- **Replaces Windows Widgets:** if you want, Win+W opens this panel instead.
- **Light on your PC:** one 1 MB program. It uses about 1 MB of memory and no CPU while the clock is off and the panel is closed, and 1 to 2 MB
  with the clock on the desktop. The clock stops when the screen is off.
- **Private:** no news, no adverts, no account, no telemetry. Only the weather uses the internet, and only after you pick a city.

![The panel with the clock, weather, calendar, the PC's status, a to-do list and notes](docs/images/panel.png)

Light and dark follow Windows:

![The same panel in light mode](docs/images/light.png)

## Install

1. Download `DeskWidgetsSetup.exe` from the [latest release](https://github.com/ahanafabid01/desk-widgets/releases/latest).
2. Run it and follow the steps. Windows asks for administrator rights, because Desk Widgets goes into Program Files.

Prefer not to install? Download `DeskWidgets.exe` and run it from any folder.

> [!NOTE]
> The files are not code-signed, so Windows may show "Windows protected your PC". Choose **More info**, then **Run anyway**.
> Each release lists SHA-256 checksums so you can check your download.

**Requires** 64-bit Windows 10 or Windows 11. Tested on Windows 11.

**To remove it,** open Settings > Apps > Installed apps > Desk Widgets > Uninstall. Your to-do list and notes stay in
`%APPDATA%\Desk Widgets`; delete that folder if you do not want them.

## Use

| To | Do this |
|---|---|
| Open or close the panel | Click its icon next to the clock, or press Win+W if you turned that on |
| Close it | Click elsewhere, or press Esc |
| Choose widgets and settings | The gear in the panel, or right-click the icon |
| Reorder widgets, change city or units | The three dots on a widget |
| Tick or remove a to-do | Click it or its cross, or press Space or Del |
| Put the clock on the desktop | The palette on the Clock widget, then **On the desktop** |
| Move or resize the clock | Drag it, or drag an edge or corner. A corner keeps its shape |
| Change the clock | Right-click it. If it is locked, right-click the icon next to the system clock |

## Coming from Desk Clock

Desk Widgets 2.0 replaces [Desk Clock](https://github.com/ahanafabid01/desk-clock). The first start takes over your design, colours, size and place,
and offers to remove the old app.

## Replace Windows Widgets

Tick **Open Desk Widgets with Win+W** during setup, or turn it on under the gear. This does two things, and turning it off undoes both:

- Win+W opens this panel. Windows keeps that shortcut for itself, so the app watches the keyboard for it. It reacts to nothing else and
  keeps nothing. Win+W does not reach it while a program that runs as administrator is in front.
- Windows Widgets is switched off with the policy Microsoft provides for that (`AllowNewsAndInterests`), which needs administrator
  rights once. The taskbar button may stay until you sign out and in again. If it was already off, nothing is changed.

## Weather and privacy

The weather comes from [Open-Meteo](https://open-meteo.com) (CC BY 4.0), which is free for non-commercial use. The app sends the city name
you type and that city's coordinates, rounded to about a kilometre. It never uses your location.

## Build from source

You need [Rust](https://rustup.rs) and [Inno Setup 7](https://jrsoftware.org/isinfo.php). No other packages are used.

```bat
git clone https://github.com/ahanafabid01/desk-widgets.git
cd desk-widgets
build.cmd
```

This runs the tests and creates `DeskWidgets.exe` and `DeskWidgetsSetup.exe`.

## Project structure

| Path | Contents |
|---|---|
| [`src/main.rs`](src/main.rs) | The panel, tray icon, Win+W and settings |
| [`src/clock.rs`](src/clock.rs), [`src/gallery.rs`](src/gallery.rs) | The clock on the desktop and the window with its designs and options |
| [`src/designs/`](src/designs), [`src/kit.rs`](src/kit.rs) | The 360 designs and the tools they are drawn with |
| [`src/cards.rs`](src/cards.rs), [`src/draw.rs`](src/draw.rs) | The widgets and drawing |
| [`src/weather.rs`](src/weather.rs), [`src/dates.rs`](src/dates.rs) | Weather and calendar |
| [`src/replace.rs`](src/replace.rs) | Switches Windows Widgets off and back on |
| [`src/win.rs`](src/win.rs), [`src/gdip.rs`](src/gdip.rs) | The parts of Windows' API and of its drawing library in use |
| [`tools/setup.iss`](tools/setup.iss) | The installer |
| [`packaging/`](packaging) | Package definition |
