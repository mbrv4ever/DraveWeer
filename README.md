# DraveWeer

Het weerbericht en de verwachting voor jouw plaats, groot en duidelijk. **Gemaakt in Rust: supersnel, één klein programma (± 12 MB), niets installeren. Nieuw in 2.1: Leon leest het weer voor.**

![DraveWeer](docs/scherm.jpg)

## 🎬 Uitlegvideo

[![Uitlegvideo DraveWeer](https://dravenlock.nl/video/DraveWeer.jpg)](https://dravenlock.nl/video/DraveWeer.mp4)

[▶ Bekijk de uitlegvideo](https://dravenlock.nl/video/DraveWeer.mp4) (ongeveer 1,5 minuut, Nederlands)

*Categorie: Tools en kantoor · versie 2.1*

## ⬇️ Downloaden (Windows, niets installeren)

### [👉 Download DraveWeer 2.1](https://github.com/mbrv4ever/DraveWeer/releases/latest)

1. Klik op de link en download het **.zip**-bestand.
2. Pak het uit: rechtsklik → **Alles uitpakken...**
3. Dubbelklik op **DraveWeer.exe**.

> Zie je een blauw scherm "Windows heeft uw pc beschermd"? Klik op **Meer informatie** → **Toch uitvoeren**.

Had je DraveWeer 1.x of 2.0? Zet `draveweer_cfg.json` uit de oude map naast de nieuwe **DraveWeer.exe**, dan heb je meteen je favorieten terug.

## Wat kan het?

- Plaats zoeken, met keuze als er meer plaatsen met dezelfde naam zijn.
- Het weer van nu met een groot, bewegend weericoon (regen, sneeuw, bliksem).
- Drie meters: temperatuur, wind (pijl = waar hij vandaan komt) en luchtvochtigheid.
- Het weer van vandaag en morgen in **gewone taal**, met een oranje rand bij storm of onweer.
- **Nieuw in 2.1: Leon leest het weer voor.** Klik op *Vertel het weer* (of F2): hoe het nu is, en vandaag en morgen. De stem zit in het programma, er gaat niets over internet.
- Grafiek van de komende 24 uur met de kans op regen, en 7 dagkaarten.
- Favorieten, en hij onthoudt je laatste plaats.
- **Systeemvak:** het kruisje stuurt hem naar het systeemvak, met de temperatuur als icoontje.
- Ververst vanzelf elke 10 minuten (F5 = nu). Opent maar één keer.
- Nederlands of Engels, vanzelf volgens je Windows. Snelgids in beide talen in `docs/`.

## English

The weather for your place, big and clear. Written in Rust: very fast, one small program, no installation. New in 2.1: on a Dutch Windows the voice Leon reads the weather aloud (button or F2). Plain-language forecast with storm warnings, 24-hour graph, 7-day cards, favourites and a system-tray icon showing the temperature. Dutch or English, following your Windows language. See `docs/DraveWeer-QuickGuide.pdf`.

## Vanaf de broncode

Geschreven in **Rust** (eframe/egui, ureq, tray-icon). Weergegevens: [Open-Meteo](https://open-meteo.com) (gratis, geen sleutel).

```
cargo build --release
```

Testen zonder venster: `DraveWeer.exe --zelftest` (uitslag in `cache\zelftest.txt`, plus voorbeeld-wavs van Leon).
De stem van Leon staat als losse stukjes in `stem/` (16-bit mono 22050 Hz), gemaakt met `gereedschap/maak_stem.py` (neuvoice); ze worden bij het bouwen in de .exe gebakken.
De oude Python-versie (1.x) staat nog in de map `python-1.x/`.

## Licentie

Vrije software onder de **GNU GPL v3.0** (zie [LICENSE](LICENSE)). Gemaakt door **Dravenlock** (Roger & Claudio). Donaties welkom, nooit verplicht: [paypal.me/roger076](https://paypal.me/roger076) · service@dravenlock.nl
