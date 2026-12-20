# Sherlock

Sherlock is a standalone binary that provides various tools that may be useful for a Battlesnake Developer.

Some of them may be documented here

## Replaying Games Howto

### Install Sherlock and move it to a place on your path

```bash
# PreReq Install Rust
# Rustup will help you there!
# https://rustup.rs/

# Clone the repo
git clone https://github.com/coreyja/battlesnake-rs.git
cd battlesnake-rs/sherlock

cargo build --release

cp ../target/release/sherlock ~/bin/
```

### Archive a game

```bash
sherlock archive --game-id 'GAME_ID_HERE'
```

This will save an archive of the game to `./archive`

### Replay an archive game

```bash
sherlock replay archive
```

This will start the replay server on `localhost:8085`


Now you just need to board a Board instance at your local replay server.
We can even use the live board for this!

We can navigate to something like the following to view a game we have saved in our archive!

```
https://board.battlesnake.com/?engine=http://localhost:8085&game=GAME_ID
```

### Solve a local Arena replay

Save the Arena game endpoint's JSON with a top-level `Frames` array from the
frames endpoint. Include every turn from the earliest position you want to
check up to the last living turn. Frame numbers can start above zero.

```sh
sherlock solve --game-id GAME_ID --replay replay.json --you-name SNAKE_NAME --turns-after-lose 1
```

The search walks backward on 11×11 Standard or Wrapped boards. A scored
line survives the search horizon against the modeled opponent. It does
not predict a win or model random food spawns. Start with a small horizon.
The tree can grow quickly even in Duels.
