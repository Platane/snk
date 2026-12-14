use snk_grid::{
    color::Color,
    direction::Direction,
    grid::{Grid, iter_rectangle_fill},
    point::Point,
};
use std::collections::HashMap;

const DOT_BLOCKS: &'static str = "·░▒▓█";

pub fn get_dot_block(color: Color) -> char {
    DOT_BLOCKS.chars().skip(color as usize).next().unwrap()
}

pub fn render_world(
    grid: &Grid<Color>,
    snake_head_to_tail: &[Point],
    poi_opt: Option<HashMap<Point, char>>,
) -> String {
    let mut out: String = String::new();
    for y in 0..grid.height {
        for x in 0..grid.width {
            let p = Point {
                x: x as i8,
                y: y as i8,
            };

            let char: char =
                if let Some(c) = poi_opt.as_ref().and_then(|poi| poi.get(&p)) {
                    *c
                } else if let Some(i) = snake_head_to_tail.iter().position(|s| p.eq(s)) {
                    if i == 0 {
                        '@'
                    } else {
                        let p0 = snake_head_to_tail[i - 1];
                        let dir0: Direction = (p0 - p).try_into().unwrap();

                        let dir1_opt = snake_head_to_tail
                            .get(i + 1)
                            .map(|p1| (*p1 - p).try_into().unwrap());

                        if let Some(dir1) = dir1_opt {
                            match (dir0, dir1) {
                                (Direction::DOWN, Direction::UP)
                                | (Direction::UP, Direction::DOWN) => '│',
                                (Direction::LEFT, Direction::RIGHT)
                                | (Direction::RIGHT, Direction::LEFT) => '─',
                                (Direction::LEFT, Direction::DOWN)
                                | (Direction::DOWN, Direction::LEFT) => '┐',
                                (Direction::RIGHT, Direction::DOWN)
                                | (Direction::DOWN, Direction::RIGHT) => '┌',
                                (Direction::RIGHT, Direction::UP)
                                | (Direction::UP, Direction::RIGHT) => '└',
                                (Direction::LEFT, Direction::UP)
                                | (Direction::UP, Direction::LEFT) => '┘',
                                _ => panic!("Invalid path {:?} {:?}", dir0, dir1),
                            }
                        } else {
                            match dir0 {
                                Direction::LEFT => '╴',
                                Direction::RIGHT => '╶',
                                Direction::UP => '╵',
                                Direction::DOWN => '╷',
                            }
                        }
                    }
                } else {
                    get_dot_block(grid.get_color(p))
                };

            out.push(char);
        }
        out.push('\n');
    }

    out.pop();
    out
}

pub fn read_world(
    w: &str,
) -> (
    Grid<Color>,
    Vec<Point>,
    HashMap<Point, char>,
    HashMap<char, Point>,
) {
    let w = normalize_world(w);
    let lines = w
        .split('\n')
        .map(|line| line.trim_ascii().chars().collect::<Vec<_>>())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>();

    let width = lines[0].len() as i8;
    let height = lines.len() as i8;
    let mut grid = Grid::<Color>::create_with_default(width, height);

    let mut poi = HashMap::new();

    let mut links = Vec::<(Point, Point)>::new();
    let mut head = None;
    for p in iter_rectangle_fill(width, height) {
        let char = lines[p.y as usize][p.x as usize];

        if let Some(color) = DOT_BLOCKS
            .chars()
            .position(|c| c == char)
            .and_then(|i| match i {
                0 => Some(Color::Empty),
                1 => Some(Color::Color1),
                2 => Some(Color::Color2),
                3 => Some(Color::Color3),
                4 => Some(Color::Color4),
                _ => None,
            })
        {
            grid.set(p, color)
        } else if let Some((d1, d2)) = match char {
            '┌' => Some((Direction::DOWN, Direction::RIGHT)),
            '└' => Some((Direction::UP, Direction::RIGHT)),
            '┐' => Some((Direction::DOWN, Direction::LEFT)),
            '┘' => Some((Direction::UP, Direction::LEFT)),
            '─' => Some((Direction::RIGHT, Direction::LEFT)),
            '│' => Some((Direction::UP, Direction::DOWN)),
            _ => None,
        } {
            links.push((p, p + d1));
            links.push((p, p + d2));
        } else if let Some(d1) = match char {
            '╴' => Some(Direction::LEFT),
            '╶' => Some(Direction::RIGHT),
            '╵' => Some(Direction::UP),
            '╷' => Some(Direction::DOWN),
            _ => None,
        } {
            links.push((p, p + d1));
        } else if char == '@' {
            head = Some(p);
        } else {
            poi.insert(p, char);
        }
    }

    let path = head
        .map(|head| {
            let mut path = Vec::new();

            let mut p = head;

            path.push(p);

            loop {
                let Some((p1, p2)) = links
                    .extract_if(.., move |(p1, p2)| *p1 == p || *p2 == p)
                    .next()
                else {
                    break;
                };

                p = if p1 == p { p2 } else { p1 };
                path.push(p);

                links.retain(|(pa, pb)| !((*pa == p1 && *pb == p2) || (*pb == p1 && *pa == p2)));
            }

            path
        })
        .unwrap_or_default();

    let reverse_poi = poi.iter().map(|(k, v)| (*v, *k)).collect::<HashMap<_, _>>();

    (grid, path, poi, reverse_poi)
}

fn normalize_world(w: &str) -> String {
    w.split('\n')
        .map(|line| line.trim_ascii())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}
pub fn assert_world_equal(actual: &str, expected: &str) -> () {
    let actual = normalize_world(actual);
    let expected = normalize_world(expected);

    if actual.ne(&expected) {
        panic!("\nexpected:\n{expected}\ngot:\n{actual}")
    }
}
// make the snake walk all the instruction directions (from start to end)
// return the list of cells visited in snake order (head first)
pub fn get_full_path(snake: &[Point], directions: &[Direction]) -> Vec<Point> {
    let mut full_path = snake.iter().map(|p| *p).collect::<Vec<_>>();
    full_path.reverse();
    for dir in directions.iter() {
        let p = full_path.last().unwrap();
        full_path.push(*p + *dir);
    }
    full_path.reverse();
    full_path
}

pub fn get_last_snake(snake: &[Point], directions: &[Direction]) -> Vec<Point> {
    let mut s = get_full_path(snake, directions);
    s.truncate(snake.len());
    s
}

pub fn print_sequence(grid: &Grid<Color>, snake: &[Point], directions: &[Direction]) {
    let full = get_full_path(snake, directions);
    println!("{}", render_world(grid, snake, None));
    for i in (0..directions.len()).rev() {
        println!(
            "\n{}",
            render_world(grid, &full[i..(i + snake.len())], None)
        );
    }
}

#[test]
fn it_should_render_world() {
    let mut grid = Grid::<Color>::create_with_default(12, 4);
    grid.set(Point { x: 2, y: 1 }, Color::Color1);
    grid.set(Point { x: 4, y: 1 }, Color::Color2);
    grid.set(Point { x: 6, y: 1 }, Color::Color3);
    grid.set(Point { x: 8, y: 1 }, Color::Color4);
    assert_world_equal(
        render_world(
            &grid,
            &[],
            Some(HashMap::from([(Point { x: 8, y: 2 }, '9')])),
        )
        .as_str(),
        r#"
        ············
        ··░·▒·▓·█···
        ········9···
        ············"#,
    );
}

#[test]
fn it_should_read_render_world() {
    let g = r#"
    ············
    ··░·▒·▓·█···
    ········▓···
    ····x·······
    "#;
    let (grid, path, poi, _) = read_world(g);
    assert_world_equal(render_world(&grid, &path, Some(poi)).as_str(), g);
    assert_world_equal(
        render_world(&grid, &[], None).as_str(),
        r#"
            ············
            ··░·▒·▓·█···
            ········▓···
            ············
        "#,
    );
}

#[test]
fn it_should_render_snake() {
    let grid = Grid::<Color>::create_with_default(12, 5);

    let path = [
        Point { x: 2, y: 0 },
        Point { x: 3, y: 0 },
        Point { x: 4, y: 0 },
        Point { x: 5, y: 0 },
        Point { x: 6, y: 0 },
        Point { x: 6, y: 1 },
        Point { x: 6, y: 2 },
        Point { x: 6, y: 3 },
        Point { x: 5, y: 3 },
        Point { x: 4, y: 3 },
        Point { x: 3, y: 3 },
        Point { x: 2, y: 3 },
        Point { x: 1, y: 3 },
        Point { x: 0, y: 3 },
        Point { x: 0, y: 2 },
        Point { x: 0, y: 1 },
        Point { x: 1, y: 1 },
        Point { x: 2, y: 1 },
        Point { x: 2, y: 2 },
        Point { x: 3, y: 2 },
    ];

    assert_world_equal(
        render_world(&grid, &path, None).as_str(),
        r#"
            ··@───┐·····
            ┌─┐···│·····
            │·└╴··│·····
            └─────┘·····
            ············
        "#,
    );
}

#[test]
fn it_should_read_render_snake() {
    let g = r#"
        ··@───┐·····
        ┌─┐···│·····
        │·└╴··│·····
        └─────┘·····
        ············
    "#;
    let (grid, path, poi, _) = read_world(g);

    assert_world_equal(render_world(&grid, &path, Some(poi)).as_str(), g);
}
