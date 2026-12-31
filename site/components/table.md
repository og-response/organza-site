---
title: Table
group: Showing data
order: 48
about: Rows of cells under titles, for a hundred rows or a million.
alt: A table of files with the columns Name, Size and Kind, where the picture is selected
guide: widgets-and-themes
---
- The table asks your function for the words of a cell, and only for the rows in view. A scroll through a million rows costs the same 4 µs as through a thousand.
- A press on a title sorts, and another one turns the order. The app sorts its own data.
- A drag at the edge of a title sets the width of the column, and so does Shift with Left or Right.
- The arrow keys, Home, End and the page keys select a row. Enter and a double press open it.
{{with on_select_rows}}

## Several rows, icons and rows to drag

{{picture:table-rows|A table of songs with a star before each name, where two rows are selected and a line shows where they will go}}

{{sample:table-rows}}

- With `on_select_rows` a press with Command, or Control on Windows and Linux, adds a row. Shift selects up to one, and Command-A selects all.
- `on_move` lets the user drag the selected rows. A line shows where they go, and the table scrolls when the pointer is near its edge. Option (Alt) with Up and Down does the same by the keyboard.
- `icon` puts an icon before the words of a column.
{{end}}
