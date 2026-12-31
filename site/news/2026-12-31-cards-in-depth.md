---
title: Cards in depth
about: A ring, a row and a pile of cards, a card that leans to the pointer, one with two sides, and any element turned out of the page.
needs: card_ring
---
An element can now be turned out of the page, and an eye in front of the page sees it: the far edge is shorter than the near one. Text and edges are drawn for each pixel, so they stay sharp, and the pointer finds the element where it is drawn.

Seven widgets are made of this:

- A [ring](../components/card-ring.html), a [row](../components/card-flow.html) and a [pile](../components/card-pile.html) of cards, for pictures or products.
- A [card that leans](../components/tilt-card.html), and one [with two sides](../components/flip-card.html).
- A [raised button](../components/raised-button.html) and a [loading screen](../components/loading-screen.html).

They work with the keyboard and rest when nobody uses them. For people who asked for less motion the next card is there at once. For an element of your own there is [`pose`](../components/depth.html).

Use one or two in an app, for what it is about.
