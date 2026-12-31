---
title: Cards of a dashboard
about: Seventeen parts for small cards that each say one thing, from a progress ring to a map with a way on it.
needs: soft_card
---
A dashboard is made of small cards, each with one number, one picture or one control. There are now [seventeen parts](../components/soft-card.html) for them:

- **How far something is:** a [progress ring](../components/progress-ring.html), a [journey](../components/journey.html) in a bow and a [route map](../components/route-map.html).
- **How a number went:** a [sparkline](../components/sparkline.html), [dot columns](../components/dot-columns.html) and a [pulse line](../components/pulse-line.html) for values that come one after the other.
- **To set something:** a [dial](../components/dial.html), a [level](../components/level.html), a [waveform](../components/waveform.html), a [play button](../components/play-button.html), a [round toggle](../components/round-toggle.html), a [day strip](../components/day-strip.html) and [bars to pick from](../components/pick-bars.html).
- **And** a [countdown](../components/countdown.html), an [avatar group](../components/avatar-group.html) and [eyes](../components/eyes.html) that look at the pointer.

Most of them take a `Value`: set it, and what is drawn goes to the new one from where it is. With reduced motion it is there at once. At rest they ask for no frame, and the countdown wakes the app once a second.

The route map draws the streets that the app gives it. It loads nothing, and is no map of the world.
