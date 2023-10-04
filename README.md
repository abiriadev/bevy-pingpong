# Bevy Ping Pong

A traditional Pong implementation with [Bevy](https://bevy.org).

![](./demo.png)

## Controls

| Player       | Up  | Down |
| ------------ | --- | ---- |
| Left paddle  | `W` | `S`  |
| Right paddle | `<up>` | `<down>`  |

When the ball passes a paddle, the opposing player scores a point and a fresh ball is served from the center in a random direction.

If the player hits it with the paddle's edge, then the returning angle will get sharper.

## Running

### With Nix

Run the game directly:

```sh
nix run
```

Or build a standalone, wrapped binary:

```sh
nix build
./result/bin/bevy-pingpong
```

### Developing

```sh
nix develop # get into the dev shell, if needed.

cargo run # standard build
cargo run --features dev  # incremental builds
cargo run --release # release build
```

The incremental build profile is off by default in order to let `nix build` to produce a static binary.

## How it works

The game follows Bevy's standard ECS architecture. Startup spawns the camera, walls, paddles, ball, and scoreboard. Each frame the `Update` schedule runs a chained pipeline of systems:

 1. `move_paddles`: reads the keyboard and moves each paddle within bounds.
 2. `apply_velocity`: advances the ball by its velocity.
 3. `bounce_off_walls`: reflects the ball off the top and bottom walls.
 4. `bounce_off_paddles`: AABB collision with paddles, angling the rebound by where the ball struck.
 5. `score_points`: detects a ball leaving the play field, updates the score, and serves a new ball.
 6. `update_scoreboard`: refreshes the on-screen score when it changes.

## License

MIT
