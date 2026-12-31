---
title: Context menu
group: Over the page
order: 39
about: A list of actions at the pointer.
alt: A context menu with Open, Copy with its shortcut, and Delete in red
guide: buttons-double-presses-and-context-menus
home: 6
---
Call it from `on_press` when `press.button` is `PointerButton::Secondary`. It takes the same `Menu` as the menu bar, so one function can make the items of both.

- The arrows, Home, End and the first letter move the highlight. Enter, Space, a click or the item's own key runs the item.
- `enabled_when` turns an item off, and `danger` marks one that takes something away.
- `menu_button` is a button with such a menu under it, and `open_menu_under` opens one under any element.
{{without checked_when}}
- It has no menus inside menus and no check marks yet.
{{end}}
{{with checked_when}}

## A menu in a menu, and check marks

{{picture:submenu|A menu View with a check mark at Hidden files, and beside its item Sort by another menu with Name, Size and Kind}}

`Menu::submenu` puts a menu into a menu, and `checked_when` puts a check mark before an item that is on. Both work in the menu bar of macOS too, and the [command palette](command-palette.html) lists the items of a submenu as "Sort by: Name".

{{sample:submenu}}

- A submenu opens beside its item when the pointer rests there, and by a click, Enter or Right. Left and Escape close that one alone.
- It goes to the left where the window has no room at the right.
{{end}}
