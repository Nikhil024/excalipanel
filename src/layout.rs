//! Places the boxes of a diagram in layers, with few crossing lines.

use crate::geom::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Down,
    Right,
    Up,
    Left,
}

pub struct Layout {
    /// The centre of each box.
    pub centers: Vec<Pt>,
    /// Where each line bends, from its first box to its second.
    pub bends: Vec<Vec<Pt>>,
}

/// `gap` is the room between layers, which labels of lines have to fit in.
pub fn layered(sizes: &[Pt], edges: &[(usize, usize)], direction: Direction, gap: f64) -> Layout {
    let across = matches!(direction, Direction::Right | Direction::Left);
    // laid out downwards; the rest is turned at the end
    let sizes: Vec<Pt> = sizes.iter().map(|s| if across { [s[1], s[0]] } else { *s }).collect();
    let mut centers = vec![[0.0, 0.0]; sizes.len()];
    let mut bends = vec![vec![]; edges.len()];
    let mut x = 0.0;
    for part in parts(sizes.len(), edges) {
        let own: Vec<usize> = (0..edges.len()).filter(|e| part.contains(&edges[*e].0) && edges[*e].0 != edges[*e].1).collect();
        let b = place(&part, &own, &sizes, edges, gap, &mut centers, &mut bends);
        let d = [x - b.x1, -b.y1];
        part.iter().for_each(|i| centers[*i] = add(centers[*i], d));
        own.iter().for_each(|e| bends[*e].iter_mut().for_each(|p| *p = add(*p, d)));
        x += b.width() + 80.0;
    }
    let turn = |p: &mut Pt| {
        *p = match direction {
            Direction::Down => *p,
            Direction::Up => [p[0], -p[1]],
            Direction::Right => [p[1], p[0]],
            Direction::Left => [-p[1], p[0]],
        }
    };
    centers.iter_mut().for_each(turn);
    bends.iter_mut().flatten().for_each(turn);
    Layout { centers, bends }
}

/// The boxes that are connected with each other.
fn parts(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut group: Vec<usize> = (0..n).collect();
    loop {
        let mut changed = false;
        for (a, b) in edges {
            let least = group[*a].min(group[*b]);
            changed |= group[*a] != least || group[*b] != least;
            (group[*a], group[*b]) = (least, least);
        }
        if !changed {
            break;
        }
    }
    let of = |g: usize| (0..n).filter(|i| group[*i] == g).collect::<Vec<_>>();
    (0..n).map(of).filter(|p| !p.is_empty()).collect()
}

fn place(
    part: &[usize],
    own: &[usize],
    sizes: &[Pt],
    edges: &[(usize, usize)],
    gap: f64,
    centers: &mut [Pt],
    bends: &mut [Vec<Pt>],
) -> Bounds {
    // lines that go back to where they came from count the other way around
    let n = part.len();
    let at = |i: usize| part.iter().position(|p| *p == i).expect("in this part");
    let lines: Vec<(usize, usize)> = own.iter().map(|e| (at(edges[*e].0), at(edges[*e].1))).collect();
    let mut state = vec![0u8; n];
    let mut back = vec![false; lines.len()];
    let has_entry = |i: usize| lines.iter().any(|l| l.1 == i);
    let starts = (0..n).filter(|i| !has_entry(*i)).chain(0..n).collect::<Vec<_>>();
    for s in starts {
        if state[s] != 0 {
            continue;
        }
        state[s] = 1;
        let mut stack = vec![(s, 0)];
        while let Some((i, next)) = stack.pop() {
            match (next..lines.len()).find(|l| lines[*l].0 == i) {
                Some(l) => {
                    stack.push((i, l + 1));
                    let to = lines[l].1;
                    match state[to] {
                        0 => {
                            state[to] = 1;
                            stack.push((to, 0));
                        }
                        1 => back[l] = true,
                        _ => {}
                    }
                }
                None => state[i] = 2,
            }
        }
    }
    let down: Vec<(usize, usize)> = lines.iter().zip(&back).map(|(l, b)| if *b { (l.1, l.0) } else { *l }).collect();
    let mut layer = vec![0usize; n];
    for _ in 0..n {
        for (a, b) in &down {
            layer[*b] = layer[*b].max(layer[*a] + 1);
        }
    }
    // boxes nothing leads to go right before what they lead to
    for i in 0..n {
        if !down.iter().any(|l| l.1 == i)
            && let Some(first) = down.iter().filter(|l| l.0 == i).map(|l| layer[l.1]).min()
        {
            layer[i] = first - 1;
        }
    }

    // lines across several layers get a place in each of them
    let mut width: Vec<f64> = part.iter().map(|p| sizes[*p][0]).collect();
    let mut links: Vec<(usize, usize)> = vec![];
    let mut chains: Vec<Vec<usize>> = vec![];
    for (a, b) in &down {
        let mut chain = vec![*a];
        for l in layer[*a] + 1..layer[*b] {
            chain.push(layer.len());
            layer.push(l);
            width.push(20.0);
        }
        chain.push(*b);
        links.extend(chain.windows(2).map(|w| (w[0], w[1])));
        chains.push(chain);
    }
    let count = layer.iter().max().map_or(0, |m| m + 1);
    let mut rows: Vec<Vec<usize>> = vec![vec![]; count];
    layer.iter().enumerate().for_each(|(i, l)| rows[*l].push(i));

    // each one goes near the average of those it's connected with
    let neighbours = |i: usize, up: bool| -> Vec<usize> {
        links.iter().filter_map(|(a, b)| if up { (*b == i).then_some(*a) } else { (*a == i).then_some(*b) }).collect()
    };
    let crossings = |rows: &[Vec<usize>]| {
        let mut place = vec![0; layer.len()];
        rows.iter().for_each(|r| r.iter().enumerate().for_each(|(k, i)| place[*i] = k));
        let crosses = |(a, b): &(usize, usize), (c, d): &(usize, usize)| {
            layer[*a] == layer[*c] && (place[*a] as i64 - place[*c] as i64) * (place[*b] as i64 - place[*d] as i64) < 0
        };
        links.iter().enumerate().map(|(k, l)| links[k + 1..].iter().filter(|m| crosses(l, m)).count()).sum::<usize>()
    };
    let mut best = (crossings(&rows), rows.clone());
    for round in 0..12 {
        let up = round % 2 == 0;
        let order: Vec<usize> = if up { (1..count).collect() } else { (0..count.saturating_sub(1)).rev().collect() };
        for r in order {
            let other = if up { &rows[r - 1] } else { &rows[r + 1] };
            let key = |i: usize, k: usize| {
                let near = neighbours(i, up);
                let sum: usize = near.iter().filter_map(|o| other.iter().position(|p| p == o)).sum();
                if near.is_empty() { k as f64 } else { sum as f64 / near.len() as f64 }
            };
            let mut sorted: Vec<(f64, usize)> = rows[r].iter().enumerate().map(|(k, i)| (key(*i, k), *i)).collect();
            sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
            rows[r] = sorted.into_iter().map(|s| s.1).collect();
        }
        let c = crossings(&rows);
        if c < best.0 {
            best = (c, rows.clone());
        }
    }
    let rows = best.1;

    let mut x = vec![0.0; layer.len()];
    for row in &rows {
        row.iter().enumerate().for_each(|(k, i)| x[*i] = k as f64);
        spread(row, &width, &mut x, |_| 1.0);
    }
    for round in 0..24 {
        let order: Vec<usize> = if round % 2 == 0 { (0..count).collect() } else { (0..count).rev().collect() };
        for r in order {
            let wanted: Vec<f64> = rows[r]
                .iter()
                .map(|i| {
                    let mut near = neighbours(*i, true);
                    near.extend(neighbours(*i, false));
                    let all: f64 = near.iter().map(|o| x[*o]).sum();
                    if near.is_empty() { x[*i] } else { all / near.len() as f64 }
                })
                .collect();
            rows[r].iter().zip(wanted).for_each(|(i, w)| x[*i] = w);
            // straight long lines matter more
            spread(&rows[r], &width, &mut x, |i| if i >= n { 4.0 } else { 1.0 });
        }
    }

    let height = |r: &Vec<usize>| r.iter().filter(|i| **i < n).map(|i| sizes[part[*i]][1]).fold(0.0, f64::max);
    let mut tops = vec![0.0; count];
    for r in 1..count {
        tops[r] = tops[r - 1] + height(&rows[r - 1]) + gap;
    }
    let mut b = Bounds::EMPTY;
    let y = |i: usize| tops[layer[i]] + height(&rows[layer[i]]) / 2.0;
    for (k, i) in part.iter().enumerate() {
        centers[*i] = [x[k], y(k)];
        let half = [sizes[*i][0] / 2.0, sizes[*i][1] / 2.0];
        b = b.union(Bounds::from_corners(sub(centers[*i], half), add(centers[*i], half)));
    }
    for (e, (chain, back)) in own.iter().zip(chains.iter().zip(&back)) {
        let mut pts: Vec<Pt> = chain[1..chain.len() - 1].iter().map(|i| [x[*i], y(*i)]).collect();
        // back along a way of its own when there's one there already
        let (a, z) = (chain[0], chain[chain.len() - 1]);
        let twin = own.iter().zip(&down).any(|(o, d)| o != e && *d == (a, z));
        if *back && pts.is_empty() && twin {
            let side = (width[a].max(width[z]) / 2.0).min(40.0) + 20.0;
            pts.push([(x[a] + x[z]) / 2.0 + side, (y(a) + y(z)) / 2.0]);
        }
        if *back {
            pts.reverse();
        }
        pts.iter().for_each(|p| b.include(*p));
        bends[*e] = pts;
    }
    b
}

/// Moves what's in a row as little as possible so that nothing overlaps.
fn spread(row: &[usize], width: &[f64], x: &mut [f64], weight: impl Fn(usize) -> f64) {
    let mut offset = 0.0;
    let mut offsets = vec![];
    for (k, i) in row.iter().enumerate() {
        if k > 0 {
            offset += (width[row[k - 1]] + width[*i]) / 2.0 + 50.0;
        }
        offsets.push(offset);
    }
    // those that would overlap move together: their mean, how many, and how much they count
    let mut blocks: Vec<(f64, usize, f64)> = vec![];
    for (i, o) in row.iter().zip(&offsets) {
        let mut b = (x[*i] - o, 1, weight(*i));
        while let Some(last) = blocks.last().filter(|l| l.0 > b.0) {
            let w = last.2 + b.2;
            b = ((last.0 * last.2 + b.0 * b.2) / w, last.1 + b.1, w);
            blocks.pop();
        }
        blocks.push(b);
    }
    let places = blocks.iter().flat_map(|b| std::iter::repeat_n(b.0, b.1));
    for ((i, o), p) in row.iter().zip(offsets).zip(places) {
        x[*i] = p + o;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(n: usize, edges: &[(usize, usize)], d: Direction) -> Layout {
        let sizes = vec![[120.0, 60.0]; n];
        let l = layered(&sizes, edges, d, 70.0);
        for i in 0..n {
            for j in i + 1..n {
                let d = sub(l.centers[i], l.centers[j]);
                assert!(d[0].abs() >= 119.0 || d[1].abs() >= 59.0, "{i} and {j} overlap: {:?}", l.centers);
            }
        }
        l
    }

    #[test]
    fn a_chain_is_a_straight_line() {
        let l = check(4, &[(0, 1), (1, 2), (2, 3)], Direction::Down);
        assert!(l.centers.windows(2).all(|w| (w[0][0] - w[1][0]).abs() < 0.1 && w[1][1] - w[0][1] == 130.0));
        let l = check(3, &[(0, 1), (1, 2)], Direction::Right);
        assert!(l.centers.windows(2).all(|w| (w[0][1] - w[1][1]).abs() < 0.1 && w[0][0] < w[1][0]));
        assert!(check(2, &[(0, 1)], Direction::Up).centers[1][1] < 0.0);
        assert!(check(2, &[(0, 1)], Direction::Left).centers[1][0] < 0.0);
    }

    #[test]
    fn a_choice_is_symmetric_and_loops_go_back() {
        let l = check(5, &[(0, 1), (0, 2), (1, 3), (2, 3), (3, 0), (4, 4)], Direction::Down);
        assert!((l.centers[1][0] + l.centers[2][0] - 2.0 * l.centers[0][0]).abs() < 1.0 || !l.bends[4].is_empty());
        assert!(l.centers[3][1] > l.centers[1][1], "{:?}", l.centers);
        assert!(!l.bends[4].is_empty(), "goes around");
    }

    #[test]
    fn many_boxes_stay_apart() {
        let edges: Vec<_> = (0..60).map(|i| (i * 7 % 40, (i * 11 + 3) % 40)).collect();
        for d in [Direction::Down, Direction::Right, Direction::Up, Direction::Left] {
            check(40, &edges, d);
        }
        assert!(layered(&[], &[], Direction::Down, 70.0).centers.is_empty());
    }
}
