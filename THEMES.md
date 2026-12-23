# Theme design

We start with a silhouette that still reads in a 40×15 pane. A large, dim layer sets the depth. A brighter shape gives the eye a place to rest. Tiny changes such as a wake, a reflection or a tail beat carry the motion. The live display has no captions, on-screen controls or status line.

Each Rust file in `src/themes` defines one five-color palette and one scene. Its file name is the CLI ID. The renderer works in a world twice as tall as the row count so circles look round on a typical terminal font. Braille provides eight points per cell for fine curves. Half-blocks hold two colors per cell for solid forms. Text, line art and density ramps add texture. A palette lookup table blends intermediate tones.

## The collection

| ID | Scene | How it moves |
| --- | --- | --- |
| `reef` | Coral Reef | Small groups follow moving leaders and give each other space. A scale is a letter or a mark, anchored to its fish. The striped flanks catch the light as the tails turn. |
| `code_rain` | Code Rain | Three layers of green glyphs recede into dark glass. Mint heads carry light between rows while a slow pulse changes only part of each trail. |
| `sky` | Meteor Lake | A lilac crescent lights overlapping ridges. Seven staggered meteor paths draw tapering trails above a lake that breaks the reflection into ripples. |
| `city` | Night Express | Lit windows build a skyline behind the track. Rain crosses the lights at different depths while a bright train glides past the bridge supports. |
| `sunset` | Neon Sunset | Dark peaks cut into a striped sun. A perspective grid spreads from the vanishing point, with closer lines moving faster than distant ones. |
| `blossom` | Cherry Blossom | A branching tree frames open sky. Clusters of small flowers catch the light and petals turn as a gust carries them away from the canopy. |
| `cozy_fireplace` | Hearth | Heat travels up from the logs through a cooling grid. Wind bends the tips, and separate embers rise above the main flame and fade. |
| `rain_on_windowpane` | Rain on Glass | Small beads stick to glass until a larger drop collects them. Gravity draws winding trails over soft circles of distant light. |
| `raindrop_ripples` | Rain Rings | Each impact sends out a damped circular wave. Overlapping waves reinforce or cancel one another, leaving short bright arcs. |
| `aurora_borealis` | Northern Lights | Layered waves bend a curtain of color. Noise breaks it into vertical folds while a dark mountain ridge holds the horizon still. |
| `moonlit_ocean` | Moonlit Ocean | The moon stays fixed. The slopes of overlapping waves catch its light and split the reflection into a path of glints. |
| `misty_bamboo_grove` | Bamboo in Mist | Wind bends the upper stems more than their roots. Three depths of bamboo, drifting mist and falling leaves separate the layers. |
| `floating_river_lanterns` | River Lanterns | A winding current brings the folded lanterns closer. Their size and speed change with depth, and strips of warm light tremble below them. |
| `snow_under_streetlamp` | Snowfall | Flakes brighten as they enter a cone of lamplight. Snow builds an uneven edge along the ground in front of distant trees. |
| `firefly_forest` | Firefly Forest | Each firefly follows a curved path and pulses on its own clock. Moving haze catches the light between trunks and blades of grass. |
| `coastal_lighthouse` | Lighthouse | A rotating beam widens at a side view, narrows as it turns away and lights drifting sea mist over dark waves. |
| `midnight_train_window` | Night Train Window | Near poles and hanging wires slide past much faster than town lights and distant hills. A fixed rounded frame keeps the viewer inside the carriage. |
| `steaming_coffee_cup` | Morning Coffee | Fine lines outline the cup. Rising curls stretch and thin into lighter marks as the steam loses heat. |
| `zen_sand_garden` | Sand Garden | A contour field diverts parallel grooves around irregular stones. The phase moves slowly while the rocks stay fixed. |
| `bioluminescent_jellyfish` | Deep Sea | Bell contractions propel each jellyfish, followed by a slower glide. Waves travel down the tentacles with a delay against drifting plankton. |
| `living_topographic_map` | Living Contours | A slow slice through 3D noise changes the terrain. Marching squares traces thin contour lines and allows fewer levels in small panes. |
| `gargantua_black_hole` | Black Hole | Projected rings form an accretion disk around a dark center. Bent arcs rise above and below it, with a brighter approaching side. |
| `solar_eclipse_corona` | Solar Eclipse | Noise sampled around the rim shapes radial plasma filaments. Occasional flares brighten the edge without filling the black disk. |
| `cosmic_hourglass` | Cosmic Hourglass | Grains fall through the neck, slide sideways and settle on a slope. In live playback the glass turns between focus and break periods. |

## Live display and shell background

Coral Reef keeps the original shell artwork. Its six texture strips carry three schools, the sea floor, bubbles and surface ripples. A dedicated shader moves those layers independently at the display refresh rate. Live Rust playback uses the same silhouettes compressed for tall terminal cells, with separation and alignment between neighboring fish.

The player advances by elapsed time. It compares the new cells with the previous frame, combines changed runs into a single TrueColor ANSI buffer and flushes once. Resizing rebuilds the canvas. The Windows session guard returns to the original console buffer and restores the cursor, modes and code page on exit.

For the other backgrounds the Rust exporter samples a 104×30 grid at 24 frames per second. It packs foreground colors, background colors and glyph coordinates into a PNG, with a small glyph atlas at the bottom. The Terminal shader reads those cells and crossfades the last 16 frames into the start of a ten-second loop. It dims the prompt corner and leaves opaque text and applications untouched. The PNG is data for the shader, not a conventional wallpaper.
