# LibreCDJ

An experimental playground to develop a 4 Deck DJ Software for Linux.


## Screenshots

<img src="https://codeberg.org/obsoleszenz/librecdj/raw/branch/main/assets/screenshot-1.png"
     alt="Markdown Monster icon"
     width="70%"/>

## Goals

- 4 Decks
- Good beat jumping/looping
- Good performance
- Low latency
- As best as possible playback/resampling
- Minimal & clean user interface
- Good library management
- Completely usable with Keyboard


## Non-Goals

- No mixing/eq/effects. Use an external mixxer or something like [libredjm](https://codeberg.org/obsoleszenz/libredjm)
- Session management. Use qpwgraph for this
- Radio Broadcasting
- Stem seperation (I'm up to support stem files though)
- Rekordbox/Serato export/import
    - If there's a good crate, maybe though

## Environment variables

* `LIBRECDJ_LIBRARY`: Music library root path (default: `~/LibreCDJ`)
* `LIBRECDJ_PLAYLISTS`: Playlist path (default: `$LIBRECDJ_LIBRARY/Playlists`)
