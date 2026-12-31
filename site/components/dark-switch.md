---
title: Dark switch
group: For every day
order: 76.97
about: A sun or a moon that turns the page from light to dark, in a circle that grows from it.
alt: A light page with three cloths. A dark circle grows over it from the switch in its corner
guide: widgets-for-every-day
needs: dark_switch
---
- `on_change` draws the page in the other theme. The page is new at once and takes clicks and keys, and a picture of the old one gives way in a circle.
- `theme_wave` does the same for any other change of the look, from an element of your own.
- With reduced motion, in a browser, on iOS and on Android the page changes without the circle.
- Give [toasts](toast.html) the new theme too, with `Toasts::set_theme`.
