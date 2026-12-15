#pragma once
#include <stdint.h>

// Own one session on the UI thread. Destroy exactly once, after display callbacks stop.
typedef struct Bellwake Bellwake;
Bellwake *bellwake_create(void);
// Send the full mask on every press or release, even between display frames.
#define BELLWAKE_LEFT 1
#define BELLWAKE_RIGHT 2
#define BELLWAKE_JUMP 4
#define BELLWAKE_RESTART 8
void bellwake_buttons(Bellwake *session, uint8_t held);
void bellwake_step(Bellwake *session, uint64_t monotonic_us);
void bellwake_pause(Bellwake *session);
#define BELLWAKE_WIDTH 480
#define BELLWAKE_HEIGHT 270
// Tightly packed opaque RGBA8. Read before the next session call. Do not free.
const uint8_t *bellwake_pixels(Bellwake *session);
uint32_t bellwake_ticks(const Bellwake *session);
void bellwake_destroy(Bellwake *session);
