interface Game {
  memory: WebAssembly.Memory;
  frame(): number;
  advance(microseconds: number, input: number): void;
  pause(): void;
  ticks(): number;
  won(): number;
}

const keys: Record<string, number> = {
  KeyA: 1,
  ArrowLeft: 1,
  KeyD: 2,
  ArrowRight: 2,
  KeyW: 4,
  ArrowUp: 4,
  Space: 4,
};
const el = (id: string) => document.getElementById(id)!;
const overlay = el("overlay");
const clock = document.querySelector("time")!;
const goal = el("goal");
const prompt = goal.textContent;

async function discover(base: string) {
  try {
    const response = await fetch(
      base.replace(/\/$/, "") + "/bellwake.v1.GameService/GetCapabilities",
      {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          "Connect-Protocol-Version": "1",
        },
        body: "{}",
        signal: AbortSignal.timeout(3000),
        redirect: "error",
        credentials: "omit",
      },
    );
    if (response.ok && (await response.json()).apiVersion === 1) {
      el("connection").classList.add("online");
      el("connection").textContent = "Online";
    }
  } catch {
    /* Capability discovery never gates the game. */
  }
}

function toggle(id: string, active: boolean, label: string, key: string) {
  const button = el(id);
  button.classList.toggle("active", active);
  button.setAttribute("aria-label", label);
  button.title = label + " (" + key + ")";
}

class Chimes {
  private context?: AudioContext;
  muted = false;

  unlock() {
    if (this.muted || !window.AudioContext) return;
    this.context ??= new AudioContext();
    if (this.context.state === "suspended") void this.context.resume();
  }

  play(frequency: number, length: number, delay = 0, slide = 0) {
    if (this.muted || !this.context) return;
    const audio = this.context;
    const tone = audio.createOscillator();
    const volume = audio.createGain();
    const start = audio.currentTime + delay;
    tone.frequency.setValueAtTime(frequency, start);
    tone.frequency.linearRampToValueAtTime(frequency + slide, start + length);
    volume.gain.setValueAtTime(0, start);
    volume.gain.linearRampToValueAtTime(0.075, start + 0.008);
    volume.gain.exponentialRampToValueAtTime(0.0001, start + length);
    tone.connect(volume).connect(audio.destination);
    tone.start(start);
    tone.stop(start + length);
  }

  toggle() {
    this.muted = !this.muted;
    if (this.muted) {
      void this.context?.close();
      this.context = undefined;
    } else {
      this.unlock();
      this.play(660, 0.25);
    }
    toggle("audio", this.muted, this.muted ? "Unmute" : "Mute", "M");
  }
}

function format(ticks: number) {
  const cs = Math.floor((ticks * 100) / 60);
  const two = (n: number) => String(n).padStart(2, "0");
  return (
    two(Math.floor(cs / 6000)) +
    ":" +
    two(Math.floor(cs / 100) % 60) +
    "." +
    two(cs % 100)
  );
}

export async function start(server?: string) {
  if (server) void discover(server);
  let game: Game;
  try {
    const res = await fetch("/bellwake.wasm");
    if (!res.ok) throw Error("Missing WebAssembly module");
    const { instance } = await WebAssembly.instantiate(
      await res.arrayBuffer(),
      {},
    );
    game = instance.exports as unknown as Game;
  } catch {
    overlay.textContent = "Game unavailable. Reload to retry.";
    return;
  }

  const canvas = document.querySelector("canvas")!;
  const ctx = canvas.getContext("2d", { alpha: false })!;
  const inputs = new Map<string | number, number>();
  const sounds = new Chimes();
  let image: ImageData | undefined;
  let paused = false;
  let blurred = false;
  let last: number | undefined;
  let displayedTicks = 0;
  let finished = false;
  let animation = 0;

  function paint() {
    const address = game.frame();
    const buffer = game.memory.buffer;
    if (
      !image ||
      image.data.buffer !== buffer ||
      image.data.byteOffset !== address
    ) {
      const pixels = new Uint8ClampedArray(
        buffer,
        address,
        canvas.width * canvas.height * 4,
      );
      image = new ImageData(pixels, canvas.width, canvas.height);
    }
    ctx.putImageData(image, 0, 0);
    const ticks = game.ticks();
    if (displayedTicks !== ticks) {
      clock.textContent = format(ticks);
      displayedTicks = ticks;
    }
    if (finished !== !!game.won()) {
      finished = !finished;
      goal.textContent = finished ? "The sky whale is awake!" : prompt;
      if (finished) {
        [523, 784, 1046, 1318, 1568].forEach((hz, i) =>
          sounds.play(hz, 2.6 - i * 0.25, i * 0.09),
        );
      }
    }
  }

  function sample() {
    let input = 0;
    for (const bit of inputs.values()) input |= bit;
    return input;
  }

  function frame(now: number) {
    const dt = last === undefined ? 0 : Math.max(0, Math.min(100, now - last));
    last = now;
    game.advance(Math.round(dt * 1000), sample());
    paint();
    animation = requestAnimationFrame(frame);
  }

  function syncPause() {
    cancelAnimationFrame(animation);
    inputs.clear();
    document
      .querySelectorAll(".held")
      .forEach((button) => button.classList.remove("held"));
    game.pause();
    last = undefined;
    const stopped = paused || blurred;
    toggle("pause", stopped, stopped ? "Resume" : "Pause", "P");
    overlay.hidden = !stopped;
    overlay.textContent = "Paused";
    if (!stopped) animation = requestAnimationFrame(frame);
  }

  function changeInput(id: number | string, bit: number) {
    if (paused || blurred) return;
    if (bit) {
      if (bit === 4 && !(sample() & 4) && !finished)
        sounds.play(320, 0.18, 0, 460);
      inputs.set(id, bit);
    } else {
      inputs.delete(id);
    }
    // Preserve a complete press and release between two animation callbacks.
    game.advance(0, sample());
  }

  function restart() {
    game.advance(0, 8);
    game.advance(0, 0);
    paused = false;
    syncPause();
    paint();
  }

  function pause() {
    paused = !paused;
    syncPause();
  }
  function focusChanged() {
    blurred = document.hidden || !document.hasFocus();
    syncPause();
  }
  window.addEventListener("blur", focusChanged);
  window.addEventListener("focus", focusChanged);
  document.addEventListener("visibilitychange", focusChanged);
  window.addEventListener("keydown", (e) => {
    if (e.altKey || e.ctrlKey || e.metaKey) return;
    if (
      e.code === "Space" &&
      e.target instanceof HTMLButtonElement &&
      e.target.matches(":focus-visible")
    )
      return;
    if (!(e.code in keys) && !["KeyR", "KeyP", "KeyM", "KeyF"].includes(e.code))
      return;
    e.preventDefault();
    if (e.repeat) return;
    sounds.unlock();
    if (e.code in keys) changeInput(e.code, keys[e.code]);
    else if (e.code === "KeyR") restart();
    else if (e.code === "KeyP") pause();
    else if (e.code === "KeyM") sounds.toggle();
    else el("zoom").click();
  });
  window.addEventListener("keyup", (e) => {
    if (e.code in keys) changeInput(e.code, 0);
  });
  for (const button of document.querySelectorAll<HTMLButtonElement>(
    "[data-key]",
  )) {
    button.onpointerdown = (e) => {
      e.preventDefault();
      sounds.unlock();
      button.setPointerCapture(e.pointerId);
      if (!paused && !blurred) button.classList.add("held");
      changeInput(e.pointerId, Number(button.dataset.key));
    };
    button.onlostpointercapture = (e) => {
      button.classList.remove("held");
      changeInput(e.pointerId, 0);
    };
  }
  el("pause").onclick = pause;
  el("restart").onclick = restart;
  el("audio").onclick = () => sounds.toggle();
  if (!document.fullscreenEnabled) el("zoom").remove();
  else {
    el("zoom").onclick = async () => {
      try {
        if (document.fullscreenElement) await document.exitFullscreen();
        else await document.documentElement.requestFullscreen();
      } catch {
        /* The embedding page can disallow fullscreen. */
      }
    };
    document.onfullscreenchange = () => {
      const full = !!document.fullscreenElement;
      toggle("zoom", full, full ? "Exit fullscreen" : "Fullscreen", "F");
    };
  }
  for (const button of document.querySelectorAll("button")) {
    button.disabled = false;
    button.addEventListener("click", (e) => {
      if (e.detail) button.blur();
    });
  }
  paint();
  syncPause();
}
