---
title: Row of a file
group: For every day
order: 76.96
about: How it goes with a file: a bar while it is sent, then a check mark, or what went wrong.
alt: Three files: one is done, one is being sent, and one has failed with a button to try again
guide: widgets-for-every-day
needs: file_row
---
- `FileState` is `Waiting`, `Sending` with how much has gone, `Done`, or `Failed` with your words for why.
- Keep it in a `Value` and set it as the file goes: only this row is drawn again.
- A file that has failed gets a button to try again. All have one that takes them away. Your function is told which was pressed.
- `FileRowOptions` has the words, for an app in another language.
- Files come to it from a [place for files](file-drop.html).
