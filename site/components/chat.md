---
title: Chat
group: Showing data
order: 53
about: Messages with the newest at the end.
alt: A chat between Grace Hopper and the user about a new loom, and a field for a message below it
guide: a-chat
---
- It stays at the end while messages come. Once the user scrolls up it stays where they read, and a button counts what came since.
- `ChatMessage::child` puts anything under the words, such as a picture or [Markdown](markdown.html) that streams in.
- `on_top` asks for older messages, and `add_older` puts them over the others without a jump.
- Every message is a node, so load a long chat in parts.
