---
title: Work button
group: Motion with a reason
order: 76.06
about: A button that shows whether its work goes on, is done or has failed.
alt: A green button with a check mark and the word Published
guide: widgets-that-move-for-a-reason
needs: work_button
---
- The app holds the state in a `Value` and sets it: `Busy` at the press, then `Done` or `Failed`, and `Idle` when it is to be pressed anew.
- It is as wide as its longest words, so nothing beside it moves.
- It asks for frames while the work goes on, and for none after that.
