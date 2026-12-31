---
title: Twelve backgrounds that move
about: Satin, northern lights, liquid metal, sunlight on water. The GPU draws them behind any element, and nothing runs while nobody can see it.
needs: bg_shader
---
`bg_shader` fills an element with what a shader draws. The new crate `organza-shaders` has [twelve of them](../components/moving-backgrounds.html), from satin in slow folds to tiles that light up. Colours, scale, strength and speed can be set, and nine answer to the pointer.

They work on macOS, Windows and Linux and in a browser. A shader of your own works the same way.

Two more things came with them:

- [Frosted glass](../components/frosted-glass.html): an element blurs what the page draws behind it, as `backdrop-filter` does in CSS.
- [Gradient text](../components/gradient-text.html), and icons in a gradient.

## What to know

The GPU works out each pixel of the box in each frame, so a background over a whole window is its main work. `max_fps(30.)` halves that and looks the same for a slow one. Without a GPU it is too much for the processor. With reduced motion the background stands still.
