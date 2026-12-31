---
title: Look into the app while it runs
about: F12 opens an inspector, and an AI agent can start the app, click, type and look at it.
needs: organza-devtools
---
Start your app with `organza_devtools::run` in place of `organza_desktop::run`. A debug build then has two more things, and a release build has neither.

**An inspector.** F12 opens the tree of the page in a window of its own. Choose a node there or on the page, and it shows the place, the text, the role for a screen reader, and each property of the style and the paint that is not the default.

**A way for an AI agent to use the app.** `organza-mcp` is a server of the Model Context Protocol. With it an agent builds and starts the app, reads the page, clicks, types and takes pictures, with no window on your screen. So it can see for itself whether what it wrote works. No port is open, and the text of a password field is in no answer.

[The guide](../guide/tools-for-a-running-app.html) has the steps and all of the tools, and [the page for agents](../agents.html) says how to add them.
