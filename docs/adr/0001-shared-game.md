# Share one local simulation and renderer

Run the same fixed-step Rust simulation and pixel renderer on every client so a sequence of inputs produces the same run on every platform.
This trades native drawing flexibility and a framebuffer transfer for one set of physics, artwork and timing rules.
Clients own presentation, controls and lifecycle.
