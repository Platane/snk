use snk_grid::{
    color::Color::{self, Color3},
    direction::{DIRECTIONS, add_direction},
    grid::Grid,
    point::Point,
};

use crate::{cost::Cost, max_flow::get_max_flow};

pub fn get_max_flow_in_grid(
    color_grid: &Grid<Color>,
    get_is_sink: impl Fn(Point) -> bool,
    source: Point,
) -> Vec<(Point, Point)> {
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
    enum FlowNode {
        IN(Point),
        OUT(Point),
    }

    let get_capacity = |from: FlowNode, to: FlowNode| {
        if let FlowNode::IN(p1) = from
            && let FlowNode::OUT(p2) = to
            && p1 == p2
        {
            if get_is_sink(p1) || p1 == source {
                return 4;
            } else {
                return 1;
            };
        }

        if let FlowNode::OUT(p1) = from
            && let FlowNode::IN(p2) = to
            && p1 != p2
        // assuming p1 and p2 are neightbourn
        {
            return 1;
        }
        0
    };
    let get_cost = |from: FlowNode, to: FlowNode| -> i64 {
        match (from, to) {
            (FlowNode::IN(p1), FlowNode::OUT(p2)) if p1 == p2 => {
                Cost::from(color_grid.get_color(p1)).0.try_into().unwrap()
            }
            (FlowNode::OUT(p1), FlowNode::IN(p2)) if p1 == p2 => {
                -(Cost::from(color_grid.get_color(p1)).0 as i64)
            }
            _ => 0,
        }
    };
    let get_edges = |from: FlowNode| {
        let p = match from {
            FlowNode::IN(p) => p,
            FlowNode::OUT(p) => p,
        };

        DIRECTIONS
            .iter()
            .map(move |dir| add_direction(p, *dir))
            .filter(|next_point| {
                color_grid
                    .get_inside(*next_point)
                    .is_some_and(|c| c < Color3)
            })
            .chain(std::iter::once(p))
            .map(move |next_point| match from {
                FlowNode::IN(_) => FlowNode::OUT(next_point),
                FlowNode::OUT(_) => FlowNode::IN(next_point),
            })
    };

    let flow = get_max_flow(
        get_edges,
        get_cost,
        get_capacity,
        FlowNode::IN(source),
        |node| match node {
            FlowNode::OUT(p) => get_is_sink(p),
            _ => false,
        },
    );

    flow.into_iter()
        .filter_map(|(edge, flow)| {
            if let (FlowNode::IN(a), FlowNode::OUT(b)) = edge
                && flow == 1
            {
                Some((a, b))
            } else if let (FlowNode::OUT(a), FlowNode::IN(b)) = edge
                && flow == 1
            {
                Some((b, a))
            } else if let (FlowNode::IN(a), FlowNode::OUT(b)) = edge
                && flow == -1
            {
                Some((b, a))
            } else if let (FlowNode::OUT(a), FlowNode::IN(b)) = edge
                && flow == -1
            {
                Some((a, b))
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::debug_world::{assert_world_equal, read_world, render_world};
    use snk_grid::direction::Direction;
    use std::collections::HashMap;

    // draw an arrow on each cell the flow leaves, pointing where it goes
    // cells where the flow ends are marked with x
    fn render_flow(
        grid: &Grid<Color>,
        flow: &[(Point, Point)],
        poi: HashMap<Point, char>,
    ) -> String {
        let mut poi = poi;

        for (a, b) in flow.iter().filter(|(a, b)| a != b) {
            let dir: Direction = (*b - *a).try_into().unwrap();
            poi.entry(*a).or_insert(match dir {
                Direction::UP => '↑',
                Direction::DOWN => '↓',
                Direction::LEFT => '←',
                Direction::RIGHT => '→',
            });
        }
        for (_, b) in flow.iter() {
            poi.entry(*b).or_insert('x');
        }

        render_world(grid, &[], Some(poi))
    }

    #[test]
    fn it_should_flow_out_in_1_direction() {
        // S is the source, o are sinks
        let (grid, _, poi, reverse_poi) = read_world(
            r#"
            ·S·o·
            "#,
        );
        let source = reverse_poi[&'S'];

        let flow = get_max_flow_in_grid(&grid, |p| poi.get(&p) == Some(&'o'), source);

        assert_world_equal(
            &render_flow(&grid, &flow, poi.clone()),
            r#"
            ·S→o·
            "#,
        );
    }

    #[test]
    fn it_should_flow_out_in_4_directions() {
        let (grid, _, poi, reverse_poi) = read_world(
            r#"
            ··o··
            ·····
            o·S·o
            ·····
            ··o··
            "#,
        );
        let source = reverse_poi[&'S'];

        let flow = get_max_flow_in_grid(&grid, |p| poi.get(&p) == Some(&'o'), source);

        assert_world_equal(
            &render_flow(&grid, &flow, poi.clone()),
            r#"
            ··o··
            ··↑··
            o←S→o
            ··↓··
            ··o··
            "#,
        );
    }

    #[test]
    fn it_should_walk_around_a_color() {
        // the source is in a corner so the flow is 2
        // the second path goes around the ░ rather than through it
        let (grid, _, poi, reverse_poi) = read_world(
            r#"
            S···
            ·░o·
            ····
            "#,
        );
        let source = reverse_poi[&'S'];

        let flow = get_max_flow_in_grid(&grid, |p| poi.get(&p) == Some(&'o'), source);

        assert_world_equal(
            &render_flow(&grid, &flow, poi.clone()),
            r#"
            S→↓·
            ↓░o·
            →→↑·
            "#,
        );
    }

    #[test]
    fn it_should_reroute_the_first_path() {
        // the shortest path S -> up -> up -> up -> o blocks every second path
        // the two disjoint paths only exist if the first one is rerouted
        let (grid, _, poi, reverse_poi) = read_world(
            r#"
            ███o··█
            ███·█·█
            █···█·█
            █·█·█·█
            █·█···█
            █··S███
            ███████
            "#,
        );
        let source = reverse_poi[&'S'];

        let flow = get_max_flow_in_grid(&grid, |p| poi.get(&p) == Some(&'o'), source);

        assert_world_equal(
            &render_flow(&grid, &flow, poi.clone()),
            r#"
            ███o←←█
            ███↑█↑█
            █→→↑█↑█
            █↑█·█↑█
            █↑█→→↑█
            █↑←S███
            ███████
            "#,
        );
    }
}
