# Theme design

We start with a silhouette that still reads in a 40×15 pane. A large, dim layer sets the depth. A brighter shape gives the eye a place to rest. Tiny changes such as a wake, a reflection or a tail beat carry the motion. The live display has no captions, on-screen controls or status line.

Each Rust file in `src/themes` defines one five-color palette and one scene. Its file name is the CLI ID. The renderer works in a world twice as tall as the row count so circles look round on a typical terminal font. Braille provides eight points per cell for fine curves. Half-blocks hold two colors per cell for solid forms. Text, line art and density ramps add texture. A palette lookup table blends intermediate tones.

## The collection

| ID | Scene | How it moves |
| --- | --- | --- |
| `reef` | Coral Reef | Three staggered schools ride a travelling current. The turquoise tang and striped clownfish pass in opposite directions above a swaying coral garden. |
| `code_rain` | Code Rain | Three layers of green glyphs recede into dark glass. Mint heads carry light between rows while a slow pulse changes only part of each trail. |
| `sky` | Meteor Lake | A lilac crescent lights overlapping ridges. Seven staggered meteor paths draw tapering trails above a lake that breaks the reflection into ripples. |
| `city` | Night Express | Lit windows build a skyline behind the track. Rain crosses the lights at different depths while a bright train glides past the bridge supports. |
| `sunset` | Sunset at Sea | A low sun lights the horizon. Long waves break its reflection into ribbons of gold that spread toward the shore. |
| `blossom` | Cherry Blossom | The branches hold still while the tips sway. A falling petal shares its light between neighboring cells as it turns above the moonlit water. |
| `cozy_fireplace` | Hearth | Heat travels up from the logs through a cooling grid. Wind bends the tips, and separate embers rise above the main flame and fade. |
| `rain_on_windowpane` | Rain on Glass | Amber streetlights spread across the wet road. Cool droplets bend the light, merge and leave meandering trails on the glass. |
| `raindrop_ripples` | Rain Rings | Each impact sends out a damped circular wave. Overlapping waves reinforce or cancel one another, leaving short bright arcs. |
| `aurora_borealis` | Northern Lights | Two luminous curtains fold back on themselves above a snowy ridge. Each ray spreads light into its neighboring columns as it moves, keeping the lower edge continuous. |
| `moonlit_ocean` | Moonlit Ocean | The moon stays fixed. The slopes of overlapping waves catch its light and split the reflection into a path of glints. |
| `misty_bamboo_grove` | Bamboo in Mist | Slender leaves and jointed branches catch the light. Tapered stalks lean into the wind while drifting mist separates the nearer clusters from the forest behind them. |
| `floating_river_lanterns` | River Lanterns | Candlelit lotus petals drift diagonally downriver. The flames flicker separately and cross waves shear their reflections into short golden strokes. |
| `snow_under_streetlamp` | Snowfall | Flakes brighten as they enter a cone of lamplight. Snow builds an uneven edge along the ground in front of distant trees. |
| `firefly_forest` | Firefly Forest | Trees and low ferns frame a moonlit clearing. Fireflies trace slow curves and cast pools of golden light that fade at different times. |
| `coastal_lighthouse` | Lighthouse | On the right headland a rotating lamp sweeps left into open water. The beam narrows as it turns away, catching the mist above the waves. |
| `midnight_train_window` | Night Train Window | Near poles and hanging wires slide past much faster than town lights and distant hills. A fixed rounded frame keeps the viewer inside the carriage. |
| `steaming_coffee_cup` | Morning Coffee | Side light catches the celadon glaze, saucer and spiral of crema. Warm wisps lift from the coffee, curl apart and fade above the cup. |
| `zen_sand_garden` | Sand Garden | Slow raked grooves bend around the buried footprints of three basalt stones. Long shadows settle over the warm, grainy sand. |
| `bioluminescent_jellyfish` | Deep Sea | Light travels across the ribs of translucent bells. Each contraction lifts the body, followed by a slower glide and a delayed wave down the tentacles. |
| `living_topographic_map` | Living Contours | A slow slice through 3D noise changes the terrain. Marching squares traces thin contour lines and allows fewer levels in small panes. |
| `gargantua_black_hole` | Black Hole | Bright knots in the inner spiral overtake the outer strands. The far side of the disk bends above and below the core, and the approaching side shines brighter. |
| `solar_eclipse_corona` | Solar Eclipse | A bright bead catches the rim of the dark disk. Red plasma loops rise below long, pale streamers that shift with the solar wind. |
| `cosmic_hourglass` | Cosmic Hourglass | Grains fall through the neck, slide sideways and settle on a slope. In live playback the glass turns between focus and break periods. |

## Live display and shell background

Coral Reef keeps the original shell artwork. Six strips carry three schools, the sea floor, bubbles and surface ripples. A dedicated shader moves those layers independently. The Rust preview uses the original fish masks, colors and formation coordinates. It measures how much of each square scale falls on the top and bottom of a tall terminal cell, so fins move between rows without the whole fish jumping.

The player advances by elapsed time. It compares the new cells with the previous frame, combines changed runs into a single TrueColor ANSI buffer and flushes once. Resizing rebuilds the canvas. The Windows session guard returns to the original console buffer and restores the cursor, modes and code page on exit.

For other backgrounds, the exporter samples a 144×40 grid in Quality or a 90×25 grid in Eco, 24 times per second. It packs cell colors and glyph coordinates into a PNG, with a glyph atlas at the bottom. Quality blends two neighboring frames at each display refresh. Eco reads only the current frame. Both use a 16-frame overlap to soften the join in each ten-second loop. The shader dims the prompt corner and leaves opaque text and applications untouched. The PNG is data for the shader, not a conventional wallpaper.
