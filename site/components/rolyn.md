---
title: The look of Rolyn
group: The look of Rolyn
order: 59.91
about: A second look for an app: round controls, cards without a border, and six colours.
alt: A card with a choice between Expense and Income, a field, a select, a slider, a black button Save, a switch and six dots of colour
guide: the-look-of-rolyn
needs: gloss_tile quiet_tile
---
- `Rolyn::Sapphire.light()` and `.dark()` give a [theme](theme.html), as `Theme::light()` does, so every widget works in it. Nothing changes for an app that does not ask for it.
- The colours are Sapphire, Lagoon, Meadow, Heather, Saffron and Graphite. `Rolyn::ALL` and `name()` fill a select in the settings.
- The main button is in the colour of the words, black by day and white by night. The accent is for what is chosen and for what is measured.
- `control_radius`, `main_button`, `has_borders` and `control_fill` of `Theme` make the shape. Set them in a theme of your own.
- The larger widgets change their shape too: see [a whole window](rolyn-window.html) in this look.
- It comes from a finance app of that name, and is written anew for Organza.
