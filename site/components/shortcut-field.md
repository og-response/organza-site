---
title: Shortcut field
group: Text and values
order: 23
about: A field that takes a shortcut from the keyboard.
alt: A field with the label Quick note, which holds a shortcut and a cross
guide: numbers-dates-colours-and-long-choices
---
- After a press the next keys with Command, Control or Option are the shortcut, also when a menu item of the app has them.
- Escape leaves it as it was. Backspace or the cross takes it away, and `on_change` gets `None`.
- It holds a `Key`, which `MenuItem::shortcut` takes.
