# Keep play independent of the server

A run requires no account or network access. Clients may discover capabilities asynchronously through ConnectRPC, with no capabilities enabled when discovery fails.
Keeping saves, leaderboards, multiplayer and voice out of the initial protocol lets the local game ship before those features have identity and trust models.
