---
title: Title bar of a window
group: The header of a window
order: 76.81
about: A bar for a window that has none of the system, with tabs, a search or a name in it.
alt: A window with three tabs and the buttons to minimize, maximize and close in its title bar, a row of tools under it and a list of folders
guide: the-header-of-a-window
needs: window_bar
---
- Give the window `decorations: false`. A press on a free place of the bar moves it, and a double press maximizes it.
- On macOS the system keeps its three buttons. Set where they stand with `window_buttons`, and the bar leaves that place free, and takes it back in full screen.
- On Windows and Linux the bar draws the buttons itself, as in the picture. On Windows 11 the one that maximizes shows the snap layouts.
- It is 12 px higher than the controls in it. A [toolbar](toolbar.html) goes right under it, so there is no empty gap between the two rows.
- `Theme::compact` makes both rows lower, for a file manager or an editor.
