---
title: The look of Rolyn
about: A second look for an app, in six colours, and the parts of a budget that came with it.
needs: pace_bar pace_ring forecast_line gloss_tile ambient_light floating_bar
---
Until now an Organza app had one look, by day and by night. [Rolyn](../components/rolyn.html) is a second one, after a finance app of that name: cards without a border, round controls, one colour of six, and a main button in the colour of the words. An app asks for it in one line, and every widget works in it.

With it came the parts that the app is made of. They work in every theme:

- A [bar](../components/pace-bar.html) and a [ring](../components/pace-ring.html) for a budget, with a tick where it would be right by now. Past the limit they begin again in red.
- A [line](../components/forecast-line.html) that goes on in dots for what is to come.
- [Glossy tiles](../components/gloss-tile.html) for categories, a [light](../components/ambient-light.html) at the top of a page, and a [bar that floats](../components/floating-bar.html) over its foot.

{{with on_page}}
The larger widgets have a shape of their own in it: see [a whole window](../components/rolyn-window.html) with a sidebar, tabs, tools and a table. [Oryn](https://github.com/og-response/Oryn), the file manager made with Organza, has it as a theme.

{{end}}
The shape of the look is a few new fields of `Theme`, so a theme of your own can have round controls or cards without a border too.
