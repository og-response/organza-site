---
title: Countdown
group: Cards of a dashboard
order: 59.13
about: The time that is left, whose digits roll.
alt: A card that says The loom starts in, with 02, 14 and 03 in three boxes
guide: cards-that-say-one-thing
needs: countdown
---
- It counts down by itself and calls `on_end` when nothing is left.
- It wakes the app once a second, and not at every frame.
- Give it a `Value` to read what is left, or to set another time.
