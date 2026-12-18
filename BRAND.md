# The NightCave brand

**A dark, quiet desk where the only strong colour is the light from your devices.**

<p><img src="icon.svg" width="96" alt="The NightCave logo: a mouse in its cave"></p>

## Logo

A mouse in its cave. The arch is also the n in NightCave.

- `icon.svg` is the logo. `icon-small.svg` is for 32 px and below: no scroll wheel, and edges that
  land on whole pixels.
- Always keep it on its Forest tile, flat, in these colours. No gradients, glows, outlines or tilting.
- Leave a quarter of its width clear on every side.
- Next to the name, put the logo on the left, with a gap of about a third of its width.

After changing either drawing, run `npm run icons`. It makes the app, tray and installer icons.

## Name

NightCave: one word, capital N and C. Never Night Cave, Nightcave or NIGHTCAVE.

## Colour

| | |
| --- | --- |
| Forest | `#12382f` |
| Parchment | `#eee7d3` |

Everything is made from these two. In dark mode the app is Forest with Parchment text; in light mode
it's the other way round. It follows Windows unless you choose one on the main screen.

| In the app | Dark | Light |
| --- | --- | --- |
| Background | `#102d26` | `#eee7d3` |
| Panels | `#183c33` | `#f7f2e4` |
| Text, sliders, what's selected | `#eee7d3` | `#12382f` |
| Secondary text | `#a9b8a8` | `#4a5f55` |
| Charging | `#74dc8c` | `#1b7f3f` |
| Low battery | `#ff9d90` | `#b3261e` |

- The only bright colours are charging, low battery and the devices' own lights. Don't add others.
- Charging green is much brighter than Forest, and always comes with a bolt, so it isn't taken for
  part of the theme.
- The drawn keyboard and mouse have the real ones' colours. Each version they're sold in is listed in
  `src/lib/looks.svelte.ts`.
- Text needs a contrast of at least 4.5 to 1.

`src/app.css` has the full set. `index.html` and the title bar in `src-tauri/src/main.rs` repeat the
background and text colours, so change them together.

## Type

Segoe UI Variable, which comes with Windows 11, and Segoe UI on Windows 10. Semibold for the name
and headings, regular for the rest.

## Words

Short and plain. Say what happened and what to do next: "Press a key or move the mouse to wake
them". Sentence case, no exclamation marks, and be open about what doesn't work.
