use snk_grid::{
    color::Color,
    direction::{DIRECTIONS, add_direction},
    grid::{Grid, iter_rectangle_hull},
    point::Point,
};
use std::{collections::HashSet, debug_assert};

#[cfg(test)]
use snk_grid::grid_ascii::get_ascii_grid;

#[cfg(test)]
use crate::debug_world::{assert_world_equal, read_world};

//
// a cell is outside if
//   - it is on the margin around the map
//   - if a path connects 2 outside cell without crossing itself, every cell of the path is outside
//
//

#[derive(Clone, Debug)]
pub struct OutsideGrid(Grid<bool>);

impl OutsideGrid {
    pub fn create_with_dimension(width: i8, height: i8) -> Self {
        Self(Grid::<bool>::create_with_value(width, height, false))
    }

    pub fn create_from_grid_color(grid_color: &Grid<Color>, walkable: Color) -> Self {
        let mut s = OutsideGrid::create_with_dimension(grid_color.width, grid_color.height);

        expand_from_changed(
            &mut s,
            |p| grid_color.get_inside(p).is_some_and(|c| c <= walkable),
            iter_rectangle_hull(grid_color.width + 2, grid_color.height + 2).map(|p| Point {
                x: p.x - 1,
                y: p.y - 1,
            }),
        );

        s
    }

    pub fn is_outside(&self, p: Point) -> bool {
        self.0.get_inside(p).is_none_or(|a| a)
    }
}

//
// move a square on the grid
// if the square have two adjacent outside, and the 2 other cells are walkable, then they can be marked outside
//
// notice that is does not found all outside
fn expand_from_changed(
    grid_outside: &mut OutsideGrid,
    get_is_walkable: impl Fn(Point) -> bool,
    changed: impl Iterator<Item = Point>, // assume to be new outside cell
) {
    let mut changed: HashSet<Point> = changed.collect();

    while let Some(p) = changed.iter().next() {
        let p = *p;
        changed.remove(&p);

        debug_assert!(grid_outside.is_outside(p));

        for dir in DIRECTIONS {
            let u = add_direction(p, dir);
            if grid_outside.is_outside(u) {
                for d in [
                    dir.get_counter_clock_rotated(),
                    dir.get_counter_clock_rotated().get_opposite(),
                ] {
                    let a = add_direction(p, d);
                    let b = add_direction(u, d);

                    if get_is_walkable(a) && get_is_walkable(b) {
                        for p in [a, b] {
                            if grid_outside.0.is_inside(p) && !grid_outside.is_outside(p) {
                                grid_outside.0.set(p, true);
                                changed.insert(p);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn it_should_compute_the_cost_to_outside() {
    let (grid, _, _, _) = read_world(
        r#"
            ······
            ░░▓··░
            ▓░···▓
            ░····░
            ·░░·░▓
        "#,
    );

    let og = OutsideGrid::create_from_grid_color(&grid, Color::Empty);

    assert_world_equal(
        &get_ascii_grid(grid.width, grid.height, |p| {
            if og.is_outside(p) { "o" } else { "·" }.to_string()
        }),
        r#"
            oooooo
            ···oo·
            ··ooo·
            ··ooo·
            o·····
        "#,
    );
}
