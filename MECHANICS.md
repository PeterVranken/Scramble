# Mechanics (all values estimated from general knowledge of the 1981 game; no evidence was provided)

- Screen 256x224 virtual, scaled to window. Top bar score; bottom bar stage progress, fuel gauge, lives.
- Auto-scroll 40 px/s (+10% per loop, max +50%). Ship: 70 px/s sideways, 60 px/s vertical.
- Controls: arrows/WASD move, Z/Space laser (hold), X bomb (press).
- Laser: 220 px/s, range 90 px, max 4 at once, 0.12 s cooldown. Bomb: forward speed = scroll+35, gravity 140, max 2.
- Fuel 100, drains 1.6/s; shooting a fuel tank gives +25. At 0 the ship sinks 40 px/s.
- Touching ground, ceiling or any enemy kills the ship. 3 lives; restart at the start of the current stage.
- Score: rocket 50 (80 once launched), fuel tank 150, mystery 100, UFO 100, meteor 80, base 800.
- 6 stages of 800 px: mountains+rockets, UFOs, meteors, tunnel, city, maze, then the base. Destroying the base completes the loop; next loop is faster.
- Rockets launch when the ship is 50-110 px away; ~30% in stage 1 never launch.
- Flags: `--screenshot <png>` (autoplay 120 frames), `--self-test <json>`.
