use serde_json::json;
use std::{fs, process::Command};

fn solve(rules: &str, name: &str) -> std::process::Output {
    let snake = |id: &str, coords: &[(i32, i32)]| {
        let body: Vec<_> = coords.iter().map(|(x, y)| json!({"X":x,"Y":y})).collect();
        json!({"Name":id,"ID":id,"Body":body,"Health":90,"Death":null})
    };
    // The west edge can only be crossed on a wrapped board.
    let target = snake(
        "target",
        &[
            (0, 5),
            (0, 4),
            (1, 4),
            (2, 4),
            (2, 5),
            (2, 6),
            (1, 6),
            (0, 6),
            (0, 7),
        ],
    );
    let other = snake("other", &[(5, 3), (5, 2), (5, 1)]);
    let replay = json!({
        "Game":{"ID":"fixture","Width":11,"Height":11,"SnakeTimeout":500,"Map":rules,
        "Ruleset":{"name":rules,"foodSpawnChance":"15","minimumFood":"1","damagePerTurn":"15"}},
        "LastFrame":{"Turn":40},
        "Frames":[{"Turn":39,"Snakes":[other,target],"Food":[],"Hazards":[]}]
    });
    let path = std::env::temp_dir().join(format!(
        "sherlock-{}-{rules}-{name}.json",
        std::process::id()
    ));
    fs::write(&path, replay.to_string()).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_sherlock"))
        .args(["solve", "-g", "fixture", "-y", name, "-t", "0", "--replay"])
        .arg(&path)
        .output()
        .unwrap();
    fs::remove_file(path).unwrap();
    output
}

#[test]
fn standard_stops_at_the_edge() {
    let result = solve("standard", "target");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("safe options were [Right]"));
}

#[test]
fn wrapped_keeps_both_paths() {
    let result = solve("wrapped", "target");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let text = String::from_utf8_lossy(&result.stdout);
    assert!(
        text.contains("you SnakeId(0): left") && text.contains("you SnakeId(0): right"),
        "{text}"
    );
}

#[test]
fn absent_player_does_not_fall_back_to_opponent() {
    let result = solve("standard", "absent");
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Missing replay turn 38"));
}
