// Owner: SENDAI (created 2026-12-29). Spec: SAO/docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md §14b
//! A schematic for a circuit nobody has drawn: imported ones. The parts sit in a grid and are swapped about until the wires are short (simulated annealing,
//! always the same for the same circuit); then every wire looks for its way around the parts. One that finds none, or only a long one, becomes a pair of
//! names. Wires of different nodes cross at right angles and never touch, which the test for the hand-made drawings checks here too.
use super::*;
use std::{cmp::Reverse, collections::{BTreeSet, BinaryHeap}};

/// The grid all wires run on, in points.
const G: i32 = 10;
/// The place of one part, in steps of that grid.
const CELL: [i32; 2] = [12, 10];

struct Dice(u64);
impl Dice {
    fn next(&mut self) -> f64 { // splitmix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) as f64 / (u64::MAX as f64 + 1.0)
    }
    fn below(&mut self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n - 1)
    }
}

/// Something with pins in the grid: a part, or a jack of the block (then `part` is None and it has one pin).
struct Item<'a> {
    part: Option<&'a Part>,
    /// node of every pin, as a number
    nets: Vec<usize>,
    slot: [i32; 2],
    place: Place,
}
fn place(slot: [i32; 2]) -> [f32; 2] {
    [0, 1].map(|i| ((slot[i] * CELL[i] + CELL[i] / 2) * G) as f32)
}
impl Item<'_> {
    fn pin(&self, n: usize) -> Pos2 {
        self.part.map_or(self.place.at.into(), |p| self.place.point(pins(p, &self.place)[n]))
    }
}

/// Which way a node that is drawn as a name everywhere wants to point: ground and negative supplies down.
#[derive(Clone, Copy, PartialEq)]
enum Rail { No, Up, Down }

struct Layout<'a> {
    items: Vec<Item<'a>>,
    rails: Vec<Rail>,
    on: Vec<Vec<(usize, usize)>>, // per node: (item, pin)
}
impl Layout<'_> {
    fn net(&self, n: usize) -> f32 {
        if self.rails[n] != Rail::No || self.on[n].len() < 2 {
            return 0.0;
        }
        let mut r = Rect::NOTHING;
        self.on[n].iter().for_each(|&(i, p)| r.extend_with(self.items[i].pin(p)));
        r.width() + 1.2 * r.height()
    }
    fn own(&self, i: usize) -> f32 {
        let it = &self.items[i];
        let Some(part) = it.part else { return 0.0 };
        let mut c = 0.0;
        for (n, net) in it.nets.iter().enumerate() {
            let dy = it.pin(n).y - it.place.at[1];
            c += match self.rails[*net] { Rail::No => 0.0, Rail::Down => 60.0 - 3.0 * dy, Rail::Up => 60.0 + 3.0 * dy };
        }
        // signals go from left to right
        if matches!(part.kind.as_str(), "opamp" | "norton" | "ota" | "inverter") && it.place.flip { c += 90.0 }
        if it.place.up && !matches!(part.kind.as_str(), "npn" | "pnp" | "diode" | "res" | "cap" | "pot") { c += 40.0 }
        c
    }
    fn around(&self, who: &[usize]) -> f32 {
        let nets: BTreeSet<usize> = who.iter().flat_map(|i| self.items[*i].nets.iter().copied()).collect();
        nets.iter().map(|n| self.net(*n)).sum::<f32>() + who.iter().map(|i| self.own(*i)).sum::<f32>()
    }
}

/// Drawn as a box or a chip below the others, with a name at every pin.
fn aside(p: &Part) -> bool {
    !matches!(p.kind.as_str(), "res" | "cap" | "pot" | "diode" | "npn" | "pnp" | "opamp" | "norton" | "ota" | "inverter" | "triode" | "pentode")
}
/// The names in a formula.
fn words(p: &Part) -> BTreeSet<&str> {
    p.value.split(|c: char| !c.is_alphanumeric() && c != '_').collect()
}
fn side_of(d: Vec2, body: Vec2) -> &'static str {
    if d.x.abs() / body.x >= d.y.abs() / body.y { if d.x < 0.0 { "left" } else { "right" } } else if d.y < 0.0 { "up" } else { "down" }
}

pub fn draw(spec: &BlockSpec) -> Drawing {
    // names -> numbers
    let mut names: Vec<&str> = vec!["0"];
    let mut number = |n| names.iter().position(|o| *o == n).unwrap_or_else(|| { names.push(n); names.len() - 1 });
    let at = |x: i32, y: i32| Place { at: place([x, y]), turn: false, flip: false, up: false, boxed: false };
    let (inner, apart): (Vec<&Part>, Vec<&Part>) = spec.parts.iter().partition(|p| !aside(p));
    let ports = spec.inputs.len().max(spec.outputs.len()) as i32;
    let high = ((inner.len() as f64 * 1.25 / 1.9).sqrt().ceil() as i32).max(ports).max(1);
    let wide = ((inner.len() as f64 * 1.25 / high as f64).ceil() as i32).max(1);
    let mut items: Vec<Item> = vec![];
    for (n, p) in inner.iter().enumerate() {
        let slot = [1 + n as i32 / high, n as i32 % high];
        // the pins a part should have, whatever the file says
        let count = pins(p, &at(0, 0)).len().min(p.nodes.len());
        items.push(Item { part: Some(p), nets: p.nodes[..count].iter().map(|n| number(n)).collect(), slot, place: at(slot[0], slot[1]) });
    }
    for (x, jacks) in [(0, &spec.inputs), (wide + 1, &spec.outputs)] {
        for (y, j) in jacks.iter().enumerate() {
            items.push(Item { part: None, nets: vec![number(&j.id)], slot: [x, y as i32], place: at(x, y as i32) });
        }
    }
    let mut rails = vec![Rail::No; names.len()];
    rails[0] = Rail::Down;
    for p in spec.parts.iter().filter(|p| p.kind == "volts") {
        let known = |c: char| c.is_ascii_digit() || " .+-*/()".contains(c);
        if let (Some(n), true) = (p.nodes.first().and_then(|n| names.iter().position(|o| o == n)), p.value.chars().all(known)) {
            if n > 0 { rails[n] = if p.value.trim_start().starts_with(['-']) || p.value.starts_with("0-") { Rail::Down } else { Rail::Up } }
        }
    }
    let mut on = vec![vec![]; names.len()];
    items.iter().enumerate().for_each(|(i, it)| it.nets.iter().enumerate().for_each(|(p, n)| on[*n].push((i, p))));
    let mut lay = Layout { items, rails, on };
    settle(&mut lay, [wide + 2, high]);

    let mut dr = Drawing { name: "All of it".into(), size: [0.0; 2], inspector: [0.0; 4], knobs: BTreeMap::new(), parts: BTreeMap::new(), wires: vec![], flags: vec![], readings: vec![], zones: vec![] };
    // knobs above, then the grid
    let across = ((wide + 2) * CELL[0] * G) as f32;
    let row = ((across / 85.0) as usize).max(1);
    for (n, k) in spec.knobs.iter().enumerate() {
        dr.knobs.insert(k.id.clone(), [50.0 + 85.0 * (n % row) as f32, 35.0 + 70.0 * (n / row) as f32]);
    }
    let top = (70 * spec.knobs.len().div_ceil(row) as i32 + 10) as f32;
    lay.items.iter_mut().for_each(|i| i.place.at[1] += top);
    let down = top + (high * CELL[1] * G) as f32;
    // nodes that the boxes below use too have to say their name up here
    let below: Vec<bool> = names.iter().map(|n| apart.iter().any(|p| p.nodes.iter().any(|o| o == n) || matches!(p.kind.as_str(), "volts" | "amps" | "latch") && words(p).contains(n))).collect();
    route(&lay, &names, &below, [((wide + 2) * CELL[0]) as usize + 1, (down as i32 / G) as usize + 1], &mut dr);
    for it in &lay.items {
        match it.part {
            Some(p) => { dr.parts.insert(p.id.clone(), it.place); }
            None => {
                let input = it.slot[0] == 0;
                let (name, at) = (names[it.nets[0]].to_string(), it.place.at);
                if !input {
                    dr.readings.push(Flag { node: name.clone(), at: [at[0] - 10.0, at[1] + 22.0], side: "right".into() });
                }
                dr.flags.push(Flag { node: name, at, side: if input { "left" } else { "right" }.into() });
            }
        }
    }
    // supplies, formulas and big chips below
    let (mut x, mut y, mut tall) = (150.0f32, down + 30.0, 0.0f32);
    let jacks: Vec<&str> = spec.inputs.iter().map(|i| i.id.as_str()).collect();
    for p in apart {
        let boxed = matches!(p.kind.as_str(), "volts" | "amps" | "latch");
        let mut here = Place { at: [0.0; 2], turn: false, flip: false, up: false, boxed };
        let half = here.body(p).size() / 2.0;
        if x + half.x + 90.0 > across.max(700.0) {
            (x, y, tall) = (150.0, y + tall, 0.0);
        }
        here.at = [((x + half.x - 60.0) / 10.0).round() * 10.0, ((y + half.y) / 10.0).round() * 10.0];
        let c = Pos2::from(here.at);
        if boxed {
            let words = words(p);
            let known = spec.parts.iter().flat_map(|q| q.nodes.iter().map(|n| n.as_str())).chain(jacks.iter().copied());
            let all: BTreeSet<&str> = known.filter(|n| *n != "0" && (words.contains(n) || p.nodes.iter().any(|o| o == n))).collect();
            let rows = all.len().div_ceil(2).max(2) as f32;
            for (n, node) in all.iter().enumerate() {
                let (right, h) = (n % 2 == 0, ((n / 2) as f32 + 0.5) / rows * 2.0 * half.y - half.y);
                let s = if right { 1.0 } else { -1.0 };
                let end = [c.x + s * (half.x + 15.0), c.y + h];
                dr.wires.push(Wire { node: node.to_string(), path: vec![[c.x + s * half.x, c.y + h], end] });
                dr.flags.push(Flag { node: node.to_string(), at: end, side: if right { "right" } else { "left" }.into() });
            }
        } else {
            for (pin, node) in pins(p, &here).iter().zip(&p.nodes) {
                let d = here.point(*pin) - c;
                dr.flags.push(Flag { node: node.clone(), at: (c + d).into(), side: side_of(d, half).into() });
            }
        }
        dr.parts.insert(p.id.clone(), here);
        x += 2.0 * half.x + 150.0;
        tall = tall.max(2.0 * half.y + 50.0);
    }
    let bottom = y + tall + 10.0;
    dr.inspector = [30.0, bottom, 460.0, 107.0];
    dr.size = [across.max(700.0), bottom + 130.0];
    dr
}

/// Swap and turn the parts until the wires are short.
fn settle(lay: &mut Layout, size: [i32; 2]) {
    let mut dice = Dice(1);
    let mut board = vec![None; (size[0] * size[1]) as usize];
    let cell = |s: [i32; 2]| (s[1] * size[0] + s[0]) as usize;
    lay.items.iter().enumerate().for_each(|(i, it)| board[cell(it.slot)] = Some(i));
    if lay.items.is_empty() {
        return;
    }
    let rounds = (lay.items.len() * 3000).min(400_000);
    for r in 0..rounds {
        let heat = 250.0 * (4.0f32 / 250.0).powf(r as f32 / rounds as f32);
        let a = dice.below(lay.items.len());
        let old = (lay.items[a].slot, lay.items[a].place);
        let jack = lay.items[a].part.is_none();
        if !jack && dice.next() < 0.35 {
            let before = lay.around(&[a]);
            let two = lay.items[a].part.is_some_and(|p| matches!(p.kind.as_str(), "res" | "cap" | "diode"));
            let p = &mut lay.items[a].place;
            match dice.below(3) { 0 => p.flip = !p.flip, 1 => p.up = !p.up, _ => {
                if two { p.turn = !p.turn } else { p.flip = !p.flip }
            } }
            if lay.around(&[a]) - before > -heat * (dice.next() as f32).max(1e-9).ln() {
                continue_from(lay, a, old);
            }
            continue;
        }
        let to = if jack { [old.0[0], dice.below(size[1] as usize) as i32] } else { [1 + dice.below(size[0] as usize - 2) as i32, dice.below(size[1] as usize) as i32] };
        let b = board[cell(to)];
        if b == Some(a) {
            continue;
        }
        let who: Vec<usize> = [Some(a), b].into_iter().flatten().collect();
        let before = lay.around(&who);
        let shift = |lay: &mut Layout, i: usize, s: [i32; 2]| { lay.items[i].slot = s; lay.items[i].place.at = place(s) };
        shift(lay, a, to);
        if let Some(b) = b { shift(lay, b, old.0) }
        if lay.around(&who) - before > -heat * (dice.next() as f32).max(1e-9).ln() {
            shift(lay, a, old.0);
            if let Some(b) = b { shift(lay, b, to) }
        } else {
            (board[cell(old.0)], board[cell(to)]) = (b, Some(a));
        }
    }
}
fn continue_from(lay: &mut Layout, a: usize, old: ([i32; 2], Place)) {
    (lay.items[a].slot, lay.items[a].place) = old;
}

const STEPS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
/// Longer or more crooked than this, two names are easier to read.
const TOO_FAR: u32 = 1100;

#[derive(Clone, Copy, Default)]
struct Spot {
    body: bool,
    label: bool,
    pin: u32,  // whose pin is here (node + 1)
    run: [u32; 2], // whose wire runs through here, across and down
    end: u32,  // whose wire turns or ends here: nobody else may cross
}

fn route(lay: &Layout, names: &[&str], below: &[bool], size: [usize; 2], dr: &mut Drawing) {
    let mut map = vec![Spot::default(); size[0] * size[1]];
    let cell = |p: Pos2| ((p.y / G as f32).round() as usize).min(size[1] - 1) * size[0] + ((p.x / G as f32).round() as usize).min(size[0] - 1);
    let fill = |r: Rect, map: &mut Vec<Spot>, f: &dyn Fn(&mut Spot)| {
        for y in (r.min.y / G as f32).ceil() as usize..=(r.max.y / G as f32).floor() as usize {
            for x in (r.min.x / G as f32).ceil() as usize..=(r.max.x / G as f32).floor() as usize {
                if x < size[0] && y < size[1] { f(&mut map[y * size[0] + x]) }
            }
        }
    };
    for it in &lay.items {
        let Some(p) = it.part else { continue };
        let mut r = it.place.body(p);
        (0..it.nets.len()).for_each(|n| r.extend_with(it.pin(n)));
        fill(r, &mut map, &|s| s.body = true);
        fill(it.place.grip(p).expand(4.0), &mut map, &|s| s.label = true);
    }
    for it in &lay.items {
        for (n, net) in it.nets.iter().enumerate() {
            let s = &mut map[cell(it.pin(n))];
            (s.body, s.pin) = (false, *net as u32 + 1);
            if lay.rails[*net] != Rail::No {
                // room for the sign
                let c = it.pin(n) + vec2(0.0, if lay.rails[*net] == Rail::Down { 6.0 } else { -6.0 });
                fill(Rect::from_center_size(c, vec2(22.0, 22.0)), &mut map, &|s| s.label = true);
            }
        }
    }
    let flag = |dr: &mut Drawing, net: usize, (i, p): (usize, usize)| {
        let it = &lay.items[i];
        let Some(part) = it.part else { return }; // a jack has its name anyway
        let side = match lay.rails[net] { Rail::Down if net == 0 => "down", _ => side_of(it.pin(p) - Pos2::from(it.place.at), it.place.body(part).size() / 2.0) };
        dr.flags.push(Flag { node: names[net].into(), at: it.pin(p).into(), side: side.into() });
    };
    let mut order: Vec<usize> = (0..names.len()).collect();
    order.sort_by_key(|n| lay.net(*n) as i64);
    for net in order {
        let all = &lay.on[net];
        if lay.rails[net] != Rail::No || all.len() < 2 {
            all.iter().for_each(|w| flag(dr, net, *w));
            continue;
        }
        let mut left: Vec<(usize, usize)> = all.clone();
        let mut pieces = vec![];
        while let Some(first) = left.pop() {
            pieces.push(first);
            let mut tree = vec![cell(lay.items[first.0].pin(first.1))];
            while !left.is_empty() {
                let goals: Vec<usize> = left.iter().map(|w| cell(lay.items[w.0].pin(w.1))).collect();
                let Some(way) = way(&map, size, net as u32 + 1, &tree, &goals) else { break };
                let end = *way.last().unwrap();
                left.retain(|w| cell(lay.items[w.0].pin(w.1)) != end);
                lay_wire(&mut map, size, net as u32 + 1, &way);
                let spot = |c: &usize| [((c % size[0]) as i32 * G) as f32, ((c / size[0]) as i32 * G) as f32];
                let corner = |w: &[usize]| w[1] + w[1] != w[0] + w[2];
                let mut path = vec![spot(&way[0])];
                path.extend(way.windows(3).filter(|w| corner(w)).map(|w| spot(&w[1])));
                path.push(spot(&end));
                dr.wires.push(Wire { node: names[net].into(), path });
                tree.extend(way);
            }
        }
        let jacked = all.iter().any(|w| lay.items[w.0].part.is_none());
        // every piece gets the name once; a jack has it anyway
        if pieces.len() > 1 || below[net] && !jacked {
            pieces.iter().for_each(|p| flag(dr, net, *p));
        }
    }
}

fn lay_wire(map: &mut [Spot], size: [usize; 2], net: u32, way: &[usize]) {
    for w in way.windows(2) {
        let down = (w[0].abs_diff(w[1]) == size[0]) as usize;
        w.iter().for_each(|c| map[*c].run[down] = net);
    }
    way.windows(3).filter(|w| w[1] + w[1] != w[0] + w[2]).for_each(|w| map[w[1]].end = net);
    [way[0], way[way.len() - 1]].iter().for_each(|c| map[*c].end = net);
}

/// The cheapest way from what is wired already to one of the goals.
fn way(map: &[Spot], size: [usize; 2], net: u32, tree: &[usize], goals: &[usize]) -> Option<Vec<usize>> {
    let mut best = vec![u32::MAX; map.len() * 4];
    let mut from = vec![u32::MAX; map.len() * 4];
    let mut heap = BinaryHeap::new();
    let other = |n: u32| n != 0 && n != net;
    for &c in tree.iter().filter(|c| !map[**c].run.iter().any(|r| other(*r))) {
        for d in 0..4 {
            best[c * 4 + d] = 0;
            heap.push(Reverse((0u32, c * 4 + d)));
        }
    }
    while let Some(Reverse((cost, at))) = heap.pop() {
        if cost > best[at] {
            continue;
        }
        let (c, d) = (at / 4, at % 4);
        if cost > 0 && goals.contains(&c) {
            let mut way = vec![c];
            let mut s = at;
            while from[s] != u32::MAX {
                s = from[s] as usize;
                way.push(s / 4);
            }
            way.reverse();
            return Some(way);
        }
        let crossing = cost > 0 && map[c].run.iter().any(|r| other(*r));
        for (n, (dx, dy)) in STEPS.iter().enumerate() {
            if (n + 2) % 4 == d && cost > 0 || crossing && n != d {
                continue; // back, or a turn on somebody else's wire
            }
            let (x, y) = ((c % size[0]) as i32 + dx, (c / size[0]) as i32 + dy);
            if x < 1 || y < 1 || x >= size[0] as i32 || y >= size[1] as i32 {
                continue;
            }
            let to = y as usize * size[0] + x as usize;
            let s = &map[to];
            let along = n % 2; // 0 across, 1 down
            if s.body || other(s.pin) || other(s.end) || other(s.run[along]) || s.run.contains(&net) {
                continue;
            }
            let new = cost + 10 + if n != d && cost > 0 { 25 } else { 0 } + if other(s.run[1 - along]) { 40 } else { 0 } + if s.label { 25 } else { 0 };
            if new < best[to * 4 + n] && new < TOO_FAR {
                best[to * 4 + n] = new;
                from[to * 4 + n] = at as u32;
                heap.push(Reverse((new, to * 4 + n)));
            }
        }
    }
    None
}
