# Awl Flow extensions

Awl Flow lists every extension in this folder under `>Extensions` → **Browse**.
Install one there, then enable it under **Installed**. Most extensions are data only. A core extension may bring a small script; it runs in a sandbox that can only reach what the owner allowed when turning it on.

## Adding an extension
1. Make a folder `extensions/<id>/` with an `extension.json` and its files.
   - The id uses lowercase letters, digits and `-`.
   - File types allowed: `.json`, `.png`, `.jpg`, `.ttf`, `.otf` and `.rhai` (scripts).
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

#### Making your own game: `"template": "custom"`
With `custom`, the `game` section is the whole game, built from Awl's own blocks. No script is needed: Awl runs it natively. `coin-catch` is a complete example to copy.

| Field | Value |
| --- | --- |
| `world` | `[width, height]` in game units, each 40–2000. The world keeps its shape and fills the game area. |
| `background` | `#rrggbb` |
| `hint` | the line under the title before a game (up to 60 characters) |
| `images` | name → PNG file in the folder (at most 16) |
| `values` | name → starting number (at most 32): lives, speed, timers… A setting can change one (`"key": "values.speed"`). |
| `objects` | the things in the game (at most 32 kinds; below) |
| `rules` | what happens when (at most 64; below) |

**Objects.** `x`, `y` (the centre), `w`, `h`, `vx`, `vy` (speed per second; objects move on their own) take a number or an expression, worked out when the object appears. Also: `name`, `image`, `color` (`#rrggbb`, when there's no picture), `round` (an oval instead of a box), `text` (words with `{expression}` parts, e.g. `"Lives {lives}"`), `hidden` (a trigger box: not drawn, still touches) and `at_start` (`false`: it only appears with `spawn`). At most 64 objects are in play at once.

**Expressions (basic maths).** Numbers, values, `name.x` (and `y w h vx vy hidden`; the first copy), `self.x`, `other.x`, `+ - * / %`, brackets, `== != < <= > >=`, `and or not`. Built in: `score`, `best` (the high score), `time`, `dt` (this frame's seconds), `width`, `height`, `mouse_x`, `mouse_y`. Functions: `random(a, b)`, `randint(a, b)`, `min`, `max`, `abs`, `floor`, `ceil`, `round`, `sqrt`, `sin`, `cos`, `clamp(v, lo, hi)`, `sign`, `count(name)`. Dividing by zero gives 0.

**Rules.** `{ "on": …, "if": "expression", "do": ["action", …] }`. `if` is optional.

| `on` | When |
| --- | --- |
| `start` | a game starts |
| `tick` | every frame; with `"object": "coin"`, once for each coin (as `self`) |
| `every` | every `"seconds"` (0.05–60); `object` works as for `tick` |
| `press` / `hold` | `"key"` goes down once / every frame while it's held. Keys: `left right up down space enter`, `a`–`z`, `0`–`9` |
| `click` | a click in the world (`mouse_x`, `mouse_y`); with `"object"`, a click on one (as `self`) |
| `touch` | `"object"` and `"other"` begin to overlap (`self` and `other`) |

**Actions.**
- `lives -= 1`, `score += 10`, `basket.x = mouse_x`, `self.vy *= -1`: change a value, the score or a field (`= += -= *= /=`). Setting `name.field` changes every copy.
- `spawn coin`, or `spawn coin at x, y`
- `remove self`, `remove other`, `remove coin` (every coin)
- `image self picture`: show another picture
- `sound point`, `sound hit`, `sound jump`, `sound win`
- `end` (game over) or `win` (game over, "YOU WIN!"). The high score is kept.

Space (or a click) starts a game and plays again after one. While a custom game is open, Awl takes only the keys its rules use.

### lyrics: desktop lyrics styles
One lyrics extension is on at a time; it styles the lyrics shown on the desktop. Every field is optional.

| Field | Value |
| --- | --- |
| `layout` | `drum` (the turning wheel) or `list` (flat lines that slide up) |
| `order` | coming lines `down` (below), `up` (above) or `none` (only the current line) |
| `before`, `after` | past and coming lines shown, 0–4 |
| `align` | `left`, `center` or `right` |
| `size` | the current line's size, 20–64 |
| `colors.text`, `colors.current` | `#rrggbb` |
| `fade` | other lines' opacity, 0.1–1 |
| `background.kind` | `none`, `lines` (a pill behind each line) or `band` (one bar behind them all) |
| `background.color`, `background_opacity` | `#rrggbb`, 0–1 |
| `padding` | room around the text in a background, 0–60: a number (top and bottom get 0.4 of it) or `{ "x": …, "y": … }` |
| `shadow` | `true` or `false` |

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

### schedule: things that happen at set times
Any extension may have a top-level `schedule`. Awl runs it while the extension is on, at the start of each slot's time, once per day (also when Awl starts or the PC wakes inside a slot). Example: `timed-wallpapers`.

```json
"schedule": {
  "images": [ { "file": "dawn.jpg", "name": "Dawn" }, { "file": "night.jpg", "name": "Night" } ],
  "slots": [
    { "at": "06:00", "wallpaper": { "image": "dawn.jpg" } },
    { "at": "21:00", "wallpaper": { "image": "night.jpg" }, "event": "evening" }
  ]
}
```
| Field | Value |
| --- | --- |
| `images` | pictures in the folder (`.png` up to 512 KB, `.jpg` up to 8 MB) offered in the editor, with names |
| `slots` | 1–12 times, `"HH:MM"` (24-hour), each different. A slot lasts until the next one; the last one runs past midnight |
| `slots[].wallpaper` | `{ "image": "<file>" }`: shown on every monitor |
| `slots[].event` | a name sent to the extension's script as `{ kind: "schedule", name }` |
| `editable` | `false` keeps the owner from changing the slots (default `true`) |

When editable, the extension's settings page in the top panel's **Extensions** tab lists the slots: change a time with − and +, pick a picture with ‹ and › (the extension's pictures, then the owner's wallpaper library), remove a slot, or **Add a time**. Only one extension with wallpaper slots is on at a time.

### core: scripts and new sections
A core extension adds its own sections and logic. Examples: `pulse` (device data, sections in all three places) and `quick-notes` (files and typing).

```json
"core": {
  "script": "main.rhai",
  "permissions": ["device", "files", "input"],
  "sections": [
    { "id": "tab", "title": "Pulse", "place": "tab" },
    { "id": "page", "title": "Pulse", "place": "drawer" },
    { "id": "pill", "title": "Pulse", "place": "border", "side": "left", "at": 0.3, "length": 150, "depth": 120 }
  ]
}
```
| Field | Value |
| --- | --- |
| `script` | a `.rhai` file in the folder ([Rhai](https://rhai.rs) language), at most 256 KB |
| `permissions` | what the script may reach, asked once when the owner turns the extension on (and revocable on its settings page) |
| `sections` | up to 4. `place`: `tab` (a top panel tab, up to 3 across extensions), `drawer` (a side panel page, up to 3) or `border` |
| border `side` | `left`, `right`, `top` or `bottom`; `at` 0–1 is where along that side its middle sits; `length` 60–480 and `depth` 40–320 (DIP) |

**The script** defines two functions. `this` is the script's own state, kept between calls.
- `on_event(e)`: `e.kind` is `start`, `click` (`e.id`), `toggle` (`e.id`, `e.on`), `submit` (`e.id`, `e.value`), `key` (`e.key`), `timer`, `schedule` (`e.name`) or `picked` (`e.file`). `e.section` says which section.
- `render(section)`: returns the section's widgets (a list, or one widget). Awl calls it after every event.

**Widgets** are maps with a `type`:
`text` (`text`, `style`: `small`/`body`/`title`/`big`), `row` and `column` (`children`), `button` (`id`, `label`), `toggle` (`id`, `label`, `on`), `bar` (`value` 0–1, `label`), `value` (`label`, `value`), `input` (`id`, `value`, `hint`; needs `input`), `image` (`file`, a PNG in the folder, `size`) and `space` (`size`). Up to 200 widgets, 8 deep, 500 characters of text each.

**What a script can call**
| Function | Needs |
| --- | --- |
| `now()` → `year`, `month`, `day`, `hour`, `minute`, `second`, `weekday` | — |
| `set_timer(ms)` (250 ms to 24 h, one shot; a `timer` event follows), `clear_timer()` | — |
| `battery()` → `percent`, `charging` (or `()`), `cpu()` → %, `memory()` → `used_gb`, `total_gb`, `percent`, `network()` → `connected`, `wifi`, `media()` → `title`, `artist`, `playing` (or `()`), `volume()` → 0–1 | `device` |
| `file_read(name)`, `file_write(name, text)`, `file_list()`, `file_delete(name)`: the extension's own folder (1 MB a file, 5 MB in all) | `files` |
| `pick_file()`: the owner chooses a file; a `picked` event brings a handle for `picked_read(handle)` | `files` |
| typing into `input` widgets | `input` |

The sandbox stops a script that runs too long at once, nests too deep or builds too much data, and after 5 errors in a row; its sections then say why. Scripts can't reach the network, other programs, or files outside what's listed here.

### animation
Reserved for a later Awl Flow release. It can be installed now but not enabled.

Only one visual and one pack are on at a time. Enabling another of the same type turns the first off. Games and core extensions have no such limit.

## Managing extensions
- **Search → `>Extensions`:** browse, install, enable and delete.
- **The top panel's Extensions tab:** a switch per extension, Settings, Delete, and Browse more.
