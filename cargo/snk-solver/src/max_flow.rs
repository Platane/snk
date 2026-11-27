use std::{
    collections::{BinaryHeap, HashMap},
    debug_assert_eq,
    fmt::Debug,
    hash::Hash,
};

pub fn get_max_flow<Node, EdgeIterator>(
    get_edges: impl Fn(Node) -> EdgeIterator,
    get_cost: impl Fn(Node, Node) -> i64,
    get_capacity: impl Fn(Node, Node) -> i64,
    source: Node,
    get_is_sink: impl Fn(Node) -> bool,
) -> HashMap<(Node, Node), i64>
where
    Node: Copy + Eq + Hash + Debug + PartialOrd,
    EdgeIterator: Iterator<Item = Node>,
{
    let mut flow = HashMap::<(Node, Node), i64>::new();

    let get_flow = |flow: &HashMap<(Node, Node), i64>, a: Node, b: Node| {
        if a < b {
            flow.get(&(a, b)).map(|v| *v)
        } else {
            flow.get(&(b, a)).map(|v| -v)
        }
        .unwrap_or_default()
    };

    let add_flow = |flow: &mut HashMap<(Node, Node), i64>, a: Node, b: Node, delta: i64| {
        if a < b {
            flow.insert(
                (a, b),
                flow.get(&(a, b)).map(|v| *v).unwrap_or_default() + delta,
            );
        } else {
            flow.insert(
                (b, a),
                -(flow.get(&(b, a)).map(|v| -v).unwrap_or_default() + delta),
            );
        }
    };

    let mut cost = 0;
    while let Some(mut path) = get_next_path_in_flow_graph(
        &get_edges,
        &get_cost,
        &get_capacity,
        source,
        &get_is_sink,
        |a, b| get_flow(&flow, a, b),
        cost,
    ) {
        path.reverse();

        for (a, b) in path.iter().zip(path.iter().skip(1)) {
            add_flow(&mut flow, *a, *b, 1);
            cost += get_cost(*a, *b);
        }
    }

    flow
}

pub fn get_next_path_in_flow_graph<Node, EdgeIterator>(
    get_edges: impl Fn(Node) -> EdgeIterator,
    get_cost: impl Fn(Node, Node) -> i64,
    get_capacity: impl Fn(Node, Node) -> i64,
    source: Node,
    get_is_sink: impl Fn(Node) -> bool,
    get_flow: impl Fn(Node, Node) -> i64,
    reclaimable_cost: i64,
) -> Option<Vec<Node>>
where
    Node: Copy + Eq + Hash + Debug + PartialOrd,
    EdgeIterator: Iterator<Item = Node>,
{
    #[derive(PartialEq, Eq, Debug)]
    struct OpenEntry<N> {
        pub node: N,
        pub cost: i64,
        pub reclaimable_cost: i64,
    }
    impl<N: Eq> Ord for OpenEntry<N> {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            (other.cost - other.reclaimable_cost)
                .cmp(&(self.cost - self.reclaimable_cost))
                .then(other.cost.cmp(&self.cost))
        }
    }
    impl<N: Eq> PartialOrd for OpenEntry<N> {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }
    struct ClosedEntry<N> {
        pub parent: N,
        pub cost: i64,
        pub reclaimable_cost: i64,
    }

    let mut visited = HashMap::<Node, ClosedEntry<Node>>::new();
    let mut open_list = BinaryHeap::<OpenEntry<Node>>::new();

    let mut min_cost: Option<(i64, Node)> = None;

    open_list.push(OpenEntry {
        node: source,
        cost: 0,
        reclaimable_cost,
    });
    visited.insert(
        source,
        ClosedEntry {
            parent: source,
            cost: 0,
            reclaimable_cost,
        },
    );

    while let Some(e) = open_list.pop()

        // while a better solution is possible
        && min_cost.is_none_or(|(c, _)| c > e.cost - e.reclaimable_cost)
    {
        //
        // optional: avoid exploring outdated branch
        if visited.get(&e.node).is_some_and(|u| u.cost < e.cost) {
            continue;
        }

        if get_is_sink(e.node) {
            if min_cost.is_none_or(|(c, _)| c > e.cost) {
                min_cost = Some((e.cost, e.node));
            }

            continue;
        }

        for to in get_edges(e.node) {
            let edge_cost = get_cost(e.node, to);
            let new_cost = e.cost + edge_cost;
            let new_reclaimable_cost = e.reclaimable_cost + edge_cost.min(0);

            let residual_flow = get_capacity(e.node, to) - get_flow(e.node, to);

            if
            // residual flow allows to pass
            residual_flow >= 1

            // it was not already visited
            // or it with a less desirable history?
            // ie: with a higher cost, or lower reclaimable // TODO think about this statement
                && visited.get(&to).is_none_or(|u| {
                    u.cost > new_cost
                        || (u.cost == new_cost && u.reclaimable_cost < new_reclaimable_cost)
                })
            {
                open_list.push(OpenEntry {
                    node: to,
                    cost: new_cost,
                    reclaimable_cost: new_reclaimable_cost,
                });
                visited.insert(
                    to,
                    ClosedEntry {
                        parent: e.node,
                        cost: new_cost,
                        reclaimable_cost: new_reclaimable_cost,
                    },
                );
            }
        }
    }

    min_cost.map(|(_, node)| {
        //
        // reconstruct the path
        // from the end to the source

        let mut p = node;
        let mut out = vec![];
        while let Some(n) = visited.get(&p) {
            out.push(p);
            p = n.parent;
            if p == source {
                break;
            }
        }
        out.push(source);

        debug_assert!(
            out.len() >= 1,
            r#"reconstructed path in residual flow is not empty"#
        );
        debug_assert_eq!(
            out.last(),
            Some(&source),
            r#"reconstructed path in residual flow ends in source"#
        );
        debug_assert_eq!(
            out.first().map(|node| get_is_sink(*node)),
            Some(true),
            r#"reconstructed path in residual flow starts in sink"#
        );

        out
    })
}
