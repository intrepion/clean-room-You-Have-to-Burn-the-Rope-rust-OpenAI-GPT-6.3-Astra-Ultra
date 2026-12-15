# Keep two desktop clients

Use winit and raw wgpu for the default desktop client and maintain GPUI as a second playable option.
GPUI owns a different rendering path on each platform, so running each window independently lets us compare presentation of the same game without nesting event loops.
