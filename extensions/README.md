# Awl Flow extensions

Awl Flow lists every extension in this folder under `>Extensions` → **Browse**.
Install one there, then enable it under **Installed**. Extensions are data only: no outside code runs inside Awl.

## Adding an extension
1. Make a folder `extensions/<id>/` with an `extension.json` and its files.
   - The id uses lowercase letters, digits and `-`.
   - File types allowed: `.json`, `.png`, `.ttf` and `.otf`.
   - At most 64 files and 20 MB.
2. Add an entry to `index.json` with the same `id`, `name`, `version`, `type`, `description` and every file in `files`.

## extension.json
```json
{ "id": "midnight", "name": "Midnight", "version": "1.0.0", "type": "visual",
  "author": "You", "description": "Up to 200 characters", "visual": { } }
```
Use one section, named after the type.

### visual: colours and shape
Every field is optional.

| Field | Value |
| --- | --- |
| `colors.border`, `colors.hover`, `colors.text` | `#rrggbb` (replace the colours taken from the wallpaper) |
| `thickness` | 8–60, the border's thickness |
| `corner_radius` | 0–60, the inner corners |
| `box_radius`, `window_radius` | 0–40 |
| `blend` | 0–80, how softly sections merge into the border |
| `frost` | 0–1 |
| `contrast` | 0.5–2 |

### pack: fonts and icons
Every field is optional.

| Field | Value |
| --- | --- |
| `font` | an installed font family for Awl's text |
| `font_file` | a `.ttf`/`.otf` in the folder, instead of `font` |
| `icon_font`, `icon_font_file` | the same for Awl's icons (Segoe Fluent Icons code points) |
| `icons` | `{ "E721": "icons/search.png" }`: a PNG (at most 512 KB) instead of that icon. Up to 64 icons. |

### game: minigames
Played from the drawer's Notifications tab (the "All up to date!" scene), beside Runner and Snake. Each game keeps its own high score.

| Field | Value |
| --- | --- |
| `template` | `runner` (jump and duck past hazards) or `snake` (eat items, don't hit yourself) |
| `title` | up to 24 characters, shown before a run |
| `pace` | 0.5–2, how fast it plays (1 = Awl's own) |
| `colors.player`, `colors.item`, `colors.hazard` | `#rrggbb` |
| `sprites.player`, `sprites.item`, `sprites.hazard` | PNGs in the folder (at most 512 KB) drawn instead of Awl's shapes |

Any number of games can be on at once.

### icon
`"icon": "icon.png"` at the top level: a square PNG (at most 512 KB) shown in the lists. In `index.json` the entry has the same `"icon"`, and the file is in `files`.

### settings
Options the owner can change in the top panel's **Extensions** tab. There can be up to 12. Each sets a field of the extension's own section; the same limits apply to it.
```json
"settings": [
  { "key": "colors.border", "label": "Border colour", "type": "choice", "default": "#0b1530",
    "options": [ { "label": "Navy", "value": "#0b1530" }, { "label": "Teal", "value": "#06262a" } ] },
  { "key": "frost", "label": "Frost", "type": "number", "min": 0.3, "max": 1, "step": 0.05, "default": 0.75 },
  { "key": "sprites.player", "label": "Ship picture", "type": "toggle", "default": true, "on": "ship.png", "off": null }
]
```
- `choice` takes up to 8 options.
- `number` takes `min`, `max` and `step`.
- `toggle` puts `on` or `off` into the field.

### animation and core
These are reserved for later Awl Flow releases. They can be installed now but not enabled.

Only one visual and one pack are on at a time. Enabling another of the same type turns the first off. Games have no such limit.

## Managing extensions
- **Search → `>Extensions`:** browse, install, enable and delete.
- **The top panel's Extensions tab:** a switch per extension, Settings, Delete, and Browse more.
