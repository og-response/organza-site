// Films of what moves in Organza. Each frame is one that Organza drew, and the page shows a picture of it until then.
//
//   <figure class="shot" data-film="films/card-ring" data-tones data-plays="on"> two <img>, light and dark </figure>
//
// - `data-film` is the file without `-light.webm`, or without `.webm` when there is one film for both tones.
// - With `data-plays="on"` it plays by itself for as long as it is in view, and with `data-plays="once"` one time when it
//   comes into view, as many of them stand in a list. Without it, and with reduced motion or a browser that saves data, it
//   waits.
// - A mouse that rests on the picture plays it, and a press, Enter or Space plays it or stops it for good. Nothing is
//   loaded before it plays, and out of view a film stands still.
// - A picture that live.js brings to life (`data-live`) is for the hand: the film shows what it does, and goes away for
//   good when a pointer or the focus comes to it.
//
// backgrounds.js uses `Film` too, with another film for each choice.
(() => {
  const isDark = () => getComputedStyle(document.documentElement).colorScheme.includes("dark");
  const still = matchMedia("(prefers-reduced-motion: reduce)");

  window.Film = class {
    /** `host` holds the picture, and `file` gives the address of the film that belongs to it now. */
    constructor(host, file) {
      const { plays, live } = host.dataset;
      const waits = still.matches || navigator.connection?.saveData;
      Object.assign(this, { host, file, held: plays !== undefined && !waits, once: plays === "once", pointed: false, shown: false });
      host.classList.add("film");
      this.video = Object.assign(document.createElement("video"), { muted: true, playsInline: true, preload: "none" });
      this.video.setAttribute("aria-hidden", "true");
      // As large as the picture is, which may be narrower than its place.
      this.video.style.width = `${host.querySelector("img").getAttribute("width")}px`;
      this.button = Object.assign(document.createElement("button"), { type: "button" });
      this.button.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true"><path class="film-play" d="M7 4.5v15l12.5-7.5z"/><path class="film-rest" d="M7 5v14M17 5v14"/></svg>';
      host.append(this.video, this.button);
      this.button.addEventListener("click", () => {
        const plays = !this.video.paused;
        Object.assign(this, { held: !plays, once: false, pointed: false });
        this.turn();
      });
      if (live !== undefined) {
        const leave = (event) => {
          if (this.button.contains(event.target)) return;
          for (const type of ["pointermove", "pointerdown", "focusin"]) host.removeEventListener(type, leave, true);
          this.leave();
        };
        for (const type of ["pointermove", "pointerdown", "focusin"]) host.addEventListener(type, leave, true);
      }
      host.addEventListener("pointerenter", (event) => {
        if (event.pointerType !== "mouse" || still.matches || live !== undefined) return;
        this.pointed = true;
        this.turn();
      });
      host.addEventListener("pointerleave", () => {
        this.pointed = false;
        this.turn();
      });
      // The picture stays below until there is a frame to show.
      this.video.addEventListener("playing", () => host.classList.add("film-runs"));
      // One that plays once shows its picture again, which says the most of it.
      this.video.addEventListener("ended", () => {
        this.held = false;
        host.classList.remove("film-runs");
        this.turn();
      });
      this.view = new IntersectionObserver((seen) => {
        this.shown = seen.at(-1).isIntersecting;
        this.turn();
      }, { threshold: 0.4 });
      this.view.observe(host);
      document.addEventListener("tone", () => this.change());
      this.turn();
    }

    /** Leaves the picture to the visitor. */
    leave() {
      this.view.disconnect();
      this.gone = true;
      this.video.pause();
      this.video.remove();
      this.button.remove();
      this.host.classList.remove("film", "film-plays", "film-runs");
    }

    /** Plays or stands still, as the visitor wants it now. */
    turn() {
      if (this.gone) return;
      const plays = this.shown && (this.held || this.pointed);
      this.host.classList.toggle("film-plays", plays);
      const picture = [...this.host.querySelectorAll("img")].find((image) => image.offsetParent) ?? this.host.querySelector("img");
      this.button.setAttribute("aria-label", `${plays ? "Stop" : "Play"} the film: ${picture.alt}`);
      this.video.loop = !this.once || this.pointed;
      if (!plays) return this.video.pause();
      if (!this.video.src) this.video.src = this.file();
      // A browser may refuse, or a pause may come before the first frame.
      this.video.play().catch(() => {});
    }

    /** Goes over to the film that `file` gives now. */
    change() {
      if (this.gone || !this.video.src || this.video.src.endsWith(this.file())) return;
      this.host.classList.remove("film-runs");
      this.video.pause();
      this.video.removeAttribute("src");
      this.video.load();
      this.turn();
    }
  };

  for (const host of document.querySelectorAll("[data-film]")) {
    const { film, tones } = host.dataset;
    new Film(host, () => `${film}${tones === undefined ? "" : isDark() ? "-dark" : "-light"}.webm`);
  }
})();
