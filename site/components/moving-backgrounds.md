---
title: Moving backgrounds
group: Effects
order: 65
about: Twelve backgrounds that the GPU draws, from satin to sunlight on water.
alt: Borealis: curtains of green light over a night sky
guide: moving-backgrounds
needs: bg_shader
toy: backgrounds
---
- They are in the crate `organza-shaders`. `bg_shader` puts one on any element, under its children and cut to its round corners.
- Colours, scale, strength, grain and speed can be set, and ease with a `transition`.
- Nine of them answer to the pointer. `follow_pointer(false)` turns that off.
- A frame is drawn only while somebody can see it. With reduced motion the background stands still.
- The GPU works out each pixel in each frame. `max_fps(30.)` halves that work, and without a GPU a background over a whole window is too much.

## The twelve

| Name | What it shows | The pointer |
| --- | --- | --- |
| `satin` | shining cloth in slow folds | |
| `borealis` | curtains of light over a night sky | |
| `bloom` | four colours that flow into each other | they make room for it |
| `pond` | a field of dots with waves in it | the dots swell |
| `skylight` | shafts of light with dust in them | they lean to it |
| `drift` | stars and a nebula | what is near moves more |
| `mercury` | liquid metal | it dents |
| `terrain` | the lines of a map | a hill rises |
| `strings` | threads of light | it plucks them |
| `dune` | hills of sand | |
| `lagoon` | sunlight on the floor of shallow water | it makes rings |
| `mosaic` | tiles that light up | those around it do |

An app carries the code of those that it names, 5 to 25 KB each. To write one of your own, see [the README of the crate](https://github.com/og-response/organza/blob/main/crates/organza-shaders/README.md).
