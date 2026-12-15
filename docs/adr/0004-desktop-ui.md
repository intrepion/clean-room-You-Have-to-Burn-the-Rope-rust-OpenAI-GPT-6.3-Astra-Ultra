# Keep desktop gameplay on raw wgpu

One winit window presents the shared game pixels with wgpu. Optional UI frameworks
paint small panels on demand, which wgpu composites in the same render pass.
This keeps the game path constant while we measure UI costs, at the price of
a software rasterizer for each framework and a headless test API for GPUI.

## Considered options

We dropped the separate GPUI window because converting and presenting every
game frame through its image pipeline made it hard to isolate UI overhead.
