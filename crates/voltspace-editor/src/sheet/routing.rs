//! One-shot orthogonal routing in sheet units. Never creates electrical nodes.
use super::*;
use std::{cmp::Reverse, collections::BinaryHeap};
use voltspace_render::diagram::{node_label_bounds, node_labels, wire_path};

pub(super) fn plan(
    p: &Project,
    sheet: &Sheet,
    nodes: [Object; 2],
    skip: Option<Object>,
) -> Option<Vec<Point>> {
    let positions = sheet.positions(&p.circuit);
    let a = Pos2::from(*positions.get(&nodes[0])?);
    let b = Pos2::from(*positions.get(&nodes[1])?);
    let area = Rect::from_two_pos(a, b).expand(16.);
    let mut obstacles = vec![];
    let mut add = |rect: Rect| {
        if area.intersects(rect) {
            obstacles.push(rect);
        }
    };
    let port = |pt: Point| Rect::from_center_size(pt.into(), Vec2::splat(1.));
    for part in &p.circuit.components {
        let pose = sheet.parts[&part.id];
        let count = part.terminals.len();
        let [body, h] = voltspace_render::diagram::symbol_half_size(count);
        // Include leads, leaving room to approach the pins at local x = ±6.
        let w = body.max(5.);
        add(Rect::from_two_pos(pose.local([-w, -h]).into(), pose.local([w, h]).into()).expand(0.5));
        for (i, id) in part.all_nodes().enumerate() {
            if !nodes.contains(&id) {
                add(port(pose.pin(i, count)));
            }
        }
    }
    for (id, &pos) in &sheet.anchors {
        if !nodes.contains(id) {
            add(port(pos));
        }
    }
    // Text is a soft obstacle. Never lose a valid body detour to dense labels.
    let hard = obstacles.len();
    let mut add_label = |label: Rect| {
        let rect = label.expand(0.35);
        if area.intersects(rect) && !rect.contains(a) && !rect.contains(b) {
            obstacles.push(rect);
        }
    };
    for part in &p.circuit.components {
        for label in voltspace_render::diagram::caption_bounds(part, sheet.parts[&part.id]) {
            add_label(label);
        }
    }
    let label_position = node_labels(p, sheet);
    for n in &p.circuit.nodes {
        if !nodes.contains(&n.id)
            && let Some(at) = label_position(n, positions[&n.id].into())
        {
            add_label(node_label_bounds(at, &n.name));
        }
    }
    let mut tracks = Vec::new();
    for w in &p.circuit.wires {
        if Some(w.id) == skip || sheet.buses.contains_key(&w.id) {
            continue;
        }
        let [start, end] = w.nodes.map(|n| positions[&n].into());
        for pair in wire_path(sheet, w.id, start, end).windows(2) {
            let line = Rect::from_two_pos(pair[0], pair[1]);
            if area.intersects(line) {
                tracks.push(line);
            }
        }
    }
    // Prefer separate lanes, but preserve the old body-only fallback.
    let route = |lines: &[Rect]| {
        if obstacles.len() > hard
            && let Some(path) = search(a, b, &obstacles, lines)
        {
            return Some(path);
        }
        search(a, b, &obstacles[..hard], lines)
    };
    if !tracks.is_empty()
        && let Some(path) = route(&tracks)
    {
        return Some(path);
    }
    route(&[])
}

// Only positive parallel overlap reserves a lane.
fn overlaps(edge: Rect, line: Rect) -> bool {
    let dir = usize::from(edge.width() == 0.);
    let side = 1 - dir;
    line.min[side] == line.max[side]
        && (line.min[side] - edge.min[side]).abs() < 1.
        && line.max[dir].min(edge.max[dir]) > line.min[dir].max(edge.min[dir])
}

fn search(a: Pos2, b: Pos2, obstacles: &[Rect], tracks: &[Rect]) -> Option<Vec<Point>> {
    let clear = |p, q| {
        let edge = Rect::from_two_pos(p, q);
        !obstacles.iter().any(|r| r.intersects(edge)) && !tracks.iter().any(|&r| overlaps(edge, r))
    };
    if a == b {
        return None;
    }
    let elbow = pos2(b.x, a.y);
    if clear(a, elbow) && clear(elbow, b) {
        return Some(vec![]); // The renderer already uses this elbow.
    }
    let alternate = pos2(a.x, b.y);
    if clear(a, alternate) && clear(alternate, b) {
        return Some(vec![alternate.into()]);
    }
    // Bound interactive work even for a very dense or imported drawing.
    if obstacles.len() + tracks.len() > 128 {
        return None;
    }
    let axis = |k: usize| {
        let min = (a[k].min(b[k]) - 16.).max(-1_000_000.);
        let max = (a[k].max(b[k]) + 16.).min(1_000_000.);
        let mut lines = vec![a[k], b[k]];
        for r in obstacles {
            lines.extend([(r.min[k] - 0.25).floor(), (r.max[k] + 0.25).ceil()]);
        }
        for r in tracks {
            lines.extend([(r.min[k] - 1.).floor(), (r.max[k] + 1.).ceil()]);
        }
        lines.retain(|v| *v >= min && *v <= max);
        lines.sort_by(f32::total_cmp);
        lines.dedup();
        lines
    };
    let (xs, ys) = (axis(0), axis(1));
    let width = xs.len();
    let size = width * ys.len();
    if size > 16_384 {
        return None;
    }
    let index = |p: Pos2| {
        let x = xs.iter().position(|v| *v == p.x)?;
        let y = ys.iter().position(|v| *v == p.y)?;
        Some(y * width + x)
    };
    let start = index(a)?;
    let goal = index(b)?;
    let point = |i: usize| pos2(xs[i % width], ys[i / width]);
    // Two states per intersection retain the incoming direction for bend costs.
    // Dijkstra weights use 1/1024 grid units. One turn costs two grid units.
    let mut queue = BinaryHeap::new();
    let mut cost = vec![u64::MAX; 2 * size];
    let mut parent = vec![usize::MAX; 2 * size];
    for dir in 0..2 {
        let state = 2 * start + dir;
        cost[state] = 0;
        queue.push(Reverse((0_u64, state)));
    }
    while let Some(Reverse((distance, state))) = queue.pop() {
        if distance != cost[state] {
            continue;
        }
        let i = state / 2;
        if i == goal {
            let mut bends = Vec::new();
            let mut cur = state;
            while cur / 2 != start {
                let prev = parent[cur];
                if prev / 2 != start && prev % 2 != cur % 2 {
                    bends.push(point(prev / 2).into());
                }
                cur = prev;
            }
            bends.reverse();
            return (bends.len() <= 128).then_some(bends);
        }
        let mut visit = |j: usize, dir: usize| {
            let next = 2 * j + dir;
            let (p, q) = (point(i), point(j));
            let step = ((p[dir] - q[dir]).abs() * 1024.).round() as u64;
            let d = distance + step.max(1) + if state % 2 == dir { 0 } else { 2048 };
            if d < cost[next] && clear(p, q) {
                cost[next] = d;
                parent[next] = state;
                queue.push(Reverse((d, next)));
            }
        };
        if !i.is_multiple_of(width) {
            visit(i - 1, 0);
        }
        if i % width + 1 < width {
            visit(i + 1, 0);
        }
        if i >= width {
            visit(i - width, 1);
        }
        if i + width < size {
            visit(i + width, 1);
        }
    }
    None
}

#[test]
fn routing_handles_fractional_pins_and_blocked_ends() {
    let a = pos2(-8., 1.5);
    let b = pos2(8., 1.5);
    let block = Rect::from_center_size(Pos2::ZERO, vec2(4., 6.));
    let bends = search(a, b, &[block], &[]).unwrap();
    assert_eq!(bends.len(), 2);
    assert_eq!(bends, search(a, b, &[block], &[]).unwrap());
    assert_eq!(
        search(a, pos2(8., 9.), &[block], &[]),
        Some(vec![[-8., 9.]])
    );
    assert_eq!(search(a, b, &[], &[]), Some(vec![]));
    assert!(search(a, Pos2::ZERO, &[block], &[]).is_none());
}

#[test]
fn routing_reserves_only_parallel_spans() {
    let line = Rect::from_two_pos(pos2(2.5, 4.), pos2(2.5, -4.));
    let blocked = |a, b| overlaps(Rect::from_two_pos(a, b), line);
    assert!(blocked(pos2(3., -6.), pos2(3., -3.)));
    assert!(!blocked(pos2(3.5, -6.), pos2(3.5, -3.)));
    assert!(!blocked(pos2(2.5, 4.), pos2(2.5, 8.)));
    assert!(!blocked(pos2(-5., 0.), pos2(5., 0.)));
    assert!(!blocked(pos2(2.5, 0.), pos2(2.5, 0.)));
}
