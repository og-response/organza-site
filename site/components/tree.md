---
title: Tree
group: Showing data
order: 49
about: Items under items, such as folders and files.
alt: A tree of a project with the folders src and widgets open and the file tree.rs selected
guide: widgets-and-themes
---
- Right opens an item and Left closes it, or goes to the one that holds it. A letter goes to the next row that starts with it.
- An item has an id that you pick. New items with the same ids stay open and selected.
- Only the rows in view are nodes: opening a folder in a tree of 110,000 items takes about 0.06 ms.
{{with on_select_items}}

## Several items, icons and items to drag

{{picture:tree-items|A tree of albums, where two songs are selected and are being dragged into the folder Morning, which has a frame}}

{{sample:tree-items}}

- A drag also goes into an item: into each that has items under it, and into a `TreeItem::folder`. That one has a frame then.
- `on_move` gets the ids and a `TreePlace`. The app moves them in its own data, and gives the tree its new items with `set_items`.
{{end}}
