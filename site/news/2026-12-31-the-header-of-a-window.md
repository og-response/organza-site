---
title: The header of a window
about: A title bar with tabs, a search field, tools that fold into a menu, and one height for all controls.
needs: window_bar tab_strip tool_row search_field
---
The top of a window is where most apps look alike, and where most of the work by hand was left. Four parts do it now:

- A [title bar](../components/window-bar.html) for a window that has none of the system. It leaves the buttons of macOS alone, and draws those of Windows and Linux.
- [Tabs](../components/tab-strip.html) that people open, close and pull to another place.
- A [search field](../components/search-field.html) that one press empties.
- [Tools](../components/tool-row.html) that go into a menu when the window gets narrow.

The controls that were there changed with them:

- Buttons, fields and lists that stand in a row have one height. Before, it was one of four. `Theme::compact` makes all of them lower, with smaller words.
- What is chosen is not as strong as the main button any more. A segment is raised, and a pressed button or a page number has a tint of the accent colour.
- A tooltip waits until the pointer rests, and titles of tabs without room scroll.
