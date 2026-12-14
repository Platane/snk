use snk_grid::{
    direction::{DIRECTIONS, add_direction},
    point::Point,
};
use std::collections::HashSet;

//
// brute for algorithm
// likely can be optimized
// probably dont matter on small enough pockets
pub fn get_longest_path_in_pocket(cells: &HashSet<Point>, source: Point) -> Option<Vec<Point>> {
    let mut open_list: Vec<Vec<Point>> = Vec::new();
    open_list.push(vec![source]);

    let mut best: Option<Vec<Point>> = None;

    while let Some(next) = open_list.pop() {
        let head = next.last().unwrap();

        for u in DIRECTIONS.iter().map(|dir| add_direction(*head, *dir)) {
            if u == source
                && next.len() > 2
                && match &best {
                    None => true,
                    Some(path) => (path).len() < next.len() + 1,
                }
            {
                best = Some(next.clone());
                continue;
            }

            if !cells.contains(&u) || next.contains(&u) {
                continue;
            }

            let mut path = next.clone();
            path.push(u);

            open_list.push(path);
        }
    }

    best
}

#[cfg(test)]
use crate::debug_world::read_world;

#[test]
fn it_should_loop_in_a_2x2_room() {
    let (_, _, poi, reverse_poi) = read_world(
        r#"
            ░░░░
            ░dx░
            ░xx░
            ░░░░
        "#,
    );
    let cells: HashSet<Point> = poi.keys().copied().collect();

    assert_eq!(
        get_longest_path_in_pocket(&cells, reverse_poi[&'d']).map(|path| path.len()),
        Some(4)
    );
}

#[test]
fn it_should_not_degenerate() {
    let (_, _, poi, reverse_poi) = read_world(
        r#"
            ░░░░░░
            ░dxxx░
            ░░░░░░
        "#,
    );
    let cells: HashSet<Point> = poi.keys().copied().collect();

    assert_eq!(
        get_longest_path_in_pocket(&cells, reverse_poi[&'d']).map(|path| path.len()),
        None
    );
}

#[test]
fn it_should_loop_in_a_complex_room_with_hole() {
    let (_, _, poi, reverse_poi) = read_world(
        r#"
            ░░░░░░░
            ░░dxx░░
            ░xx░x░░
            ░xxxxx░
            ░░░░░░░
        "#,
    );
    let cells: HashSet<Point> = poi.keys().copied().collect();

    assert_eq!(
        get_longest_path_in_pocket(&cells, reverse_poi[&'d']).map(|path| path.len()),
        Some(10)
    );
}
