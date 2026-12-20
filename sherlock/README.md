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

Combine the game metadata with a contiguous slice of Arena frames ending
at or after the last living turn. Adjust the offset and limit for your game.

```sh
id=92e2b294-f68d-4923-9490-061945851070
url="https://arena.battlesnake.com/api/games/$id"
curl -fsS "$url" -o game.json
curl -fsS "$url/frames?offset=372&limit=19" -o frames.json
jq -s '.[0] + {Frames: .[1].Frames}' game.json frames.json > replay.json
sherlock solve --game-id "$id" --replay replay.json --you-name Tester2 --turns-after-lose 1
```

This example finds Left on turn 378. The search walks backward on 11×11
Standard or Wrapped boards. A scored line survives the search horizon
against the modeled opponent. Random food spawns are excluded. Start with
a small horizon because the tree can grow quickly even in Duels.
