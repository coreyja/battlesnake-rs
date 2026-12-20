use std::{fmt::Debug, path::PathBuf};

use battlesnake_game_types::{
    compact_representation::{StandardCellBoard, WrappedCellBoard, dimensions::Square},
    types::{SnakeIDGettableGame, SnakeId, build_snake_id_map},
};
use battlesnake_minimax::paranoid::{MinMaxReturn, MinimaxSnake, WrappedScore};
use color_eyre::eyre::{Result, ensure, eyre};
use itertools::Itertools;
use serde_json::Value;

use crate::unofficial_api::{frame_to_game, get_frame_for_turn};

#[derive(clap::Args, Debug)]
pub(crate) struct Solve {
    /// Game ID to debug
    #[clap(short, long, value_parser)]
    game_id: String,

    /// Read a local replay containing Game, LastFrame and Frames instead of fetching the engine
    #[clap(long)]
    replay: Option<PathBuf>,

    /// Name of the snake to analyze
    #[clap(short, long, value_parser)]
    you_name: String,

    /// Number of turns past the last frame to check
    #[clap(short, long, value_parser, default_value_t = 20)]
    turns_after_lose: u16,

    /// Turn to start looking back from. Uses the last turn of the game if not specified
    #[clap(short, long, value_parser)]
    search_starting_turn: Option<i32>,
}

impl Solve {
    pub(crate) fn run(self) -> Result<()> {
        let body: Value = if let Some(path) = &self.replay {
            serde_json::from_reader(std::fs::File::open(path)?)?
        } else {
            ureq::get(&format!(
                "https://engine.battlesnake.com/games/{}",
                self.game_id
            ))
            .call()?
            .into_json()?
        };
        let info = &body["Game"];
        ensure!(info["ID"] == self.game_id, "Game ID mismatch");
        let last_turn = i32::try_from(
            body["LastFrame"]["Turn"]
                .as_i64()
                .ok_or_else(|| eyre!("Missing last turn"))?,
        )?;
        let start = self.search_starting_turn.unwrap_or(last_turn - 1);
        ensure!(
            (0..last_turn).contains(&start),
            "Expected a starting turn before {last_turn}"
        );
        let mut last_living = None;
        println!("Ending Turn {last_turn}");
        for turn in (0..=start).rev() {
            let fetched;
            let frame = if self.replay.is_some() {
                replay_frame(&body, turn)?
            } else {
                fetched = get_frame_for_turn(&self.game_id, turn)?;
                &fetched
            };
            // frame_to_game falls back to the first live snake for spectators.
            let snakes = frame["Snakes"]
                .as_array()
                .ok_or_else(|| eyre!("Missing snakes"))?;
            let mut matches = snakes
                .iter()
                .filter(|s| s["Name"] == self.you_name && s["Death"].is_null());
            if matches.next().is_none() {
                ensure!(last_living.is_none(), "Snake missing at turn {turn}");
                continue;
            }
            ensure!(matches.next().is_none(), "Ambiguous snake name");
            let wire = frame_to_game(frame, info, &self.you_name)?;
            ensure!(
                wire.turn == turn && wire.you.name == self.you_name,
                "Wrong frame or snake"
            );
            ensure!(
                wire.board.width == 11 && wire.board.height == 11 && wire.board.snakes.len() <= 8,
                "Expected 11x11 with up to 8 snakes"
            );
            let last = *last_living.get_or_insert_with(|| {
                println!("Last Living Turn {turn}");
                turn
            });
            let depth = (last + 1 - turn) as usize + usize::from(self.turns_after_lose);
            let ids = build_snake_id_map(&wire);
            let found = if wire.is_wrapped() {
                let board: WrappedCellBoard<u16, Square, 121, 8> =
                    wire.as_wrapped_cell_board(&ids).map_err(|e| eyre!("{e}"))?;
                let search = MinimaxSnake::from_fn(board, wire.game, turn, &|_| {}, "explorer");
                report(&search.deepend_minimax_to_turn(depth), turn)
            } else {
                ensure!(
                    wire.game.ruleset.name == "standard",
                    "Expected Standard or Wrapped"
                );
                let board: StandardCellBoard<u16, Square, 121, 8> =
                    wire.as_cell_board(&ids).map_err(|e| eyre!("{e}"))?;
                let search = MinimaxSnake::from_fn(board, wire.game, turn, &|_| {}, "explorer");
                report(&search.deepend_minimax_to_turn(depth), turn)
            };
            if found {
                return Ok(());
            }
        }
        ensure!(
            last_living.is_some(),
            "No living snake named {}",
            self.you_name
        );
        println!("No safe decision found");
        Ok(())
    }
}

fn replay_frame(body: &Value, turn: i32) -> Result<&Value> {
    body["Frames"]
        .as_array()
        .and_then(|frames| frames.iter().find(|f| f["Turn"] == turn))
        .ok_or_else(|| eyre!("Missing replay turn {turn}"))
}

fn report<G>(result: &MinMaxReturn<G, ()>, turn: i32) -> bool
where
    G: SnakeIDGettableGame<SnakeIDType = SnakeId> + Clone + Debug,
{
    let MinMaxReturn::Node {
        options,
        moving_snake_id,
        ..
    } = result
    else {
        return false;
    };
    let safe = options
        .iter()
        .filter(|(_, r)| matches!(r.score(), WrappedScore::Win(_) | WrappedScore::Scored(_)))
        .collect_vec();
    if safe.is_empty() {
        println!("At turn {turn}, there were no safe options");
        return false;
    }
    println!(
        "At turn {turn}, the safe options were {:?}",
        safe.iter().map(|(m, _)| *m).collect_vec()
    );
    println!("Turn {turn} is the decision point");
    for (m, child) in safe {
        // chosen_route on the root always follows the first option.
        let mut route = child.chosen_route();
        route.insert(0, (*moving_snake_id, *m));
        println!("At turn {turn}, {m} scores {:?}", child.score());
        for sid in route.iter().map(|(sid, _)| sid).unique() {
            let who = if sid == moving_snake_id {
                "you"
            } else {
                "opponent"
            };
            println!(
                "{who} {sid:?}: {}",
                route
                    .iter()
                    .filter(|(s, _)| s == sid)
                    .map(|(_, m)| m)
                    .join(", ")
            );
        }
    }
    true
}
