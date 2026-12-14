use snk_grid::{
    direction::{DIRECTIONS, add_direction},
    point::Point,
};
use std::{
    collections::{HashMap, HashSet},
    debug_assert_eq,
    hash::Hash,
};

#[cfg(test)]
use snk_grid::{color::Color, grid::Grid, grid_ascii::get_ascii_grid};

#[cfg(test)]
use crate::debug_world::{assert_world_equal, read_world};

#[derive(Debug)]
pub struct Block<Node> {
    pub door: Node,
    pub cells: HashSet<Node>,
}

//
// https://cp-algorithms.com/graph/cutpoints.html
// difference: our root is guarantee to not be a cut, no need to check
pub fn get_biconnected_blocks_tree<Node, EdgeIterator>(
    get_edges: impl Fn(Node) -> EdgeIterator,
    root: Node,
) -> Vec<Block<Node>>
where
    Node: Copy + Eq + PartialOrd + Hash,
    EdgeIterator: Iterator<Item = Node>,
{
    fn walk<Node, EdgeIterator>(
        get_edges: &impl Fn(Node) -> EdgeIterator,
        node: Node,
        time: u16,
        parent: Node,
        node_visited_time: &mut HashMap<Node, u16>,
        node_low_point: &mut HashMap<Node, u16>,
        walked: &mut Vec<Node>,
        blocks: &mut Vec<Block<Node>>,
    ) -> ()
    where
        Node: Copy + Eq + Hash,
        EdgeIterator: Iterator<Item = Node>,
    {
        let mut low_point = time;

        node_visited_time.insert(node, time);
        walked.push(node);

        for e in get_edges(node).filter(|e| *e != parent) {
            if let Some(e_time) = node_visited_time.get(&e) {
                // (node -> e) is a back edge
                low_point = low_point.min(*e_time);
            } else {
                let walked_e = walked.len();
                walk(
                    get_edges,
                    e,
                    time + 1,
                    node,
                    node_visited_time,
                    node_low_point,
                    walked,
                    blocks,
                );

                // (node -> e) is a tree edge

                let e_low_point = *node_low_point.get(&e).unwrap();

                low_point = low_point.min(e_low_point);

                if e_low_point >= time {
                    // node is a cut
                    // everything below e ( including e )
                    // is a block
                    let mut block_cells: HashSet<_> =
                        walked.splice(walked_e..walked.len(), []).collect();
                    block_cells.insert(node);

                    blocks.push(Block {
                        door: node,
                        cells: block_cells,
                    });
                }
            }
        }

        node_low_point.insert(node, low_point);
    };

    let mut blocks: Vec<Block<Node>> = Vec::new();
    let mut node_low_point: HashMap<Node, u16> = HashMap::new();
    let mut node_visited_time: HashMap<Node, u16> = HashMap::new();
    let mut walked: Vec<Node> = Vec::new();

    walk(
        &get_edges,
        root,
        0,
        root,
        &mut node_visited_time,
        &mut node_low_point,
        &mut walked,
        &mut blocks,
    );

    blocks
}

pub fn get_biconnected_blocks_tree_in_grid(
    get_is_walkable: impl Fn(Point) -> bool,
    source: Point,
) -> Vec<Block<Point>> {
    // source is assumed to be walkable
    debug_assert_eq!(get_is_walkable(source), true);

    get_biconnected_blocks_tree(
        |p: Point| {
            DIRECTIONS
                .iter()
                .map(move |dir| add_direction(p, *dir))
                .filter(|p| get_is_walkable(*p))
        },
        source,
    )
}

// render each cell with its depth in the block-cut tree:
// 0 = in a block hanging from the source, 1 = one door further, ...
#[cfg(test)]
fn render_blocks_depth(grid: &Grid<Color>, blocks: &[Block<Point>]) -> String {
    get_ascii_grid(grid.width, grid.height, |p| {
        if let Some((i, _)) = blocks
            .iter()
            .enumerate()
            .find(|(_, block)| block.cells.contains(&p))
        {
            i.to_string()
        } else {
            crate::debug_world::get_dot_block(grid.get(p)).to_string()
        }
    })
}

#[test]
fn it_should_find_a_simple_pocket() {
    let (grid, _, _, _) = read_world(
        r#"
            ········
            ······░·
            ·░░·░░░·
            ·░···░░·
            ·░···░░·
            ·░░░░░░·
            ········
        "#,
    );
    let source = Point { x: 0, y: 0 };

    let blocks = get_biconnected_blocks_tree_in_grid(
        |p| grid.is_inside(p) && grid.get(p) == Color::Empty,
        source,
    );

    for b in blocks.iter().clone() {
        println!("door:{:?} {:?}", b.door, b.cells);
        println!("{}", render_blocks_depth(&grid, std::slice::from_ref(b)));
    }

    assert_world_equal(
        &render_blocks_depth(&grid, &blocks),
        r#"
            000000
            000000
            ░░1░░░
            ░222░░
            ░222░░
        "#,
    );
}
