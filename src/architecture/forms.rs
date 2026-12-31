//! What tells one kind of thing from another on a diagram besides its colour: the icon in its corner, and lines that make a
//! drum of a database, a pipe of a queue and a window of a web app. The lines are drawn within the box, which stays what's
//! clicked, sized and connected.
//!
//! Icons are in the language of `crate::icons`, so that menus and tables have the same ones.

use super::{ObjectKind, Subtype};
use crate::geom::Pt;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

/// The icon of a kind that has none among those of `scene.rs`. Empty for the others.
pub fn kind_path(k: ObjectKind) -> &'static str {
    match k {
        ObjectKind::Code => "M7 5 L2.5 10 L7 15 M13 5 L17.5 10 L13 15 M11.3 3.5 L8.7 16.5",
        ObjectKind::Node => "M10 2 L17 5.5 L17 14.5 L10 18 L3 14.5 L3 5.5 Z M3 5.5 L10 9 L17 5.5 M10 9 L10 18",
        ObjectKind::Infrastructure => "M10 2.5 L16.5 6.2 L16.5 13.8 L10 17.5 L3.5 13.8 L3.5 6.2 Z O10 10 2.6 2.6",
        ObjectKind::Instance => "M2.5 6.5 L13.5 6.5 L13.5 17 L2.5 17 Z M6 6.5 L6 3 L17.5 3 L17.5 13.5 L13.5 13.5",
        _ => "",
    }
}

/// The icon of a type.
pub fn path_of(s: Subtype) -> &'static str {
    match s {
        Subtype::WebApp => "O10 10 7.5 7.5 M2.5 10 L17.5 10 M10 2.5 C5.5 6 5.5 14 10 17.5 M10 2.5 C14.5 6 14.5 14 10 17.5",
        Subtype::MobileApp => "M6 2.5 L14 2.5 L14 17.5 L6 17.5 Z M6 14.5 L14 14.5 M9 4.5 L11 4.5",
        Subtype::DesktopApp => "M2.5 3.5 L17.5 3.5 L17.5 13.5 L2.5 13.5 Z M10 13.5 L10 17 M6.5 17 L13.5 17",
        Subtype::Service => "M6.2 3.5 L13.8 3.5 L17.6 10 L13.8 16.5 L6.2 16.5 L2.4 10 Z O10 10 2.8 2.8",
        Subtype::Api => "M7.5 3 C4.5 3 6 9.2 3 10 C6 10.8 4.5 17 7.5 17 M12.5 3 C15.5 3 14 9.2 17 10 C14 10.8 15.5 17 12.5 17",
        Subtype::Function => "M5 3.5 L8 3.5 L15 16.5 M9.4 8.5 L5 16.5",
        Subtype::Job => "O10 10 7.5 7.5 M10 5.5 L10 10 L13.2 12",
        Subtype::CommandLine => "M3.5 5 L8.5 10 L3.5 15 M10.5 15 L16.5 15",
        Subtype::Database => "O10 5 6 2.4 M4 5 L4 15 C4 18.2 16 18.2 16 15 L16 5 M4 10 C4 13.2 16 13.2 16 10",
        Subtype::Cache => "M11.5 2.5 L4.5 11.5 L9.5 11.5 L8.5 17.5 L15.5 8.5 L10.5 8.5 Z",
        Subtype::Queue => "M2.5 6 L17.5 6 L17.5 14 L2.5 14 Z M6.2 6 L6.2 14 M10 6 L10 14 M13.8 6 L13.8 14",
        Subtype::Topic => "O10 10 1.8 1.8 M6.5 6 C4.2 8.3 4.2 11.7 6.5 14 M13.5 6 C15.8 8.3 15.8 11.7 13.5 14 M4 3.5 C0.6 7 0.6 13 4 16.5 M16 3.5 C19.4 7 19.4 13 16 16.5",
        Subtype::FileStorage => "M2.5 4.5 L7.5 4.5 L9.5 7 L17.5 7 L17.5 16 L2.5 16 Z",
        Subtype::Search => "O8.3 8.3 5.5 5.5 M12.4 12.4 L17.3 17.3",
        Subtype::Class => "M3 3 L17 3 L17 17 L3 17 Z M3 7.5 L17 7.5 M3 12.2 L17 12.2",
        Subtype::Interface => "O10 6.5 4 4 M10 10.5 L10 17.5",
        Subtype::Struct => "M3 3 L17 3 L17 17 L3 17 Z M3 7.5 L17 7.5 M6 11 L14 11 M6 14 L11.5 14",
        Subtype::Enum => "O4.5 5 1.2 1.2 O4.5 10 1.2 1.2 O4.5 15 1.2 1.2 M8.5 5 L17 5 M8.5 10 L17 10 M8.5 15 L17 15",
        Subtype::Table => "M2.5 3.5 L17.5 3.5 L17.5 16.5 L2.5 16.5 Z M2.5 8 L17.5 8 M2.5 12.2 L17.5 12.2 M8 8 L8 16.5",
        Subtype::Type => "M4 5.5 L4 3.5 L16 3.5 L16 5.5 M10 3.5 L10 16.5 M7.5 16.5 L12.5 16.5",
        Subtype::Cloud => "M5.5 15.5 C1.2 15.5 1.2 9.5 5.2 9.5 C5.2 4 12.5 3.2 13.6 7.8 C18.8 7.6 18.8 15.5 14.2 15.5 Z",
        Subtype::Region => "M10 17.5 C5.5 12.5 4.5 10.5 4.5 8 C4.5 0.8 15.5 0.8 15.5 8 C15.5 10.5 14.5 12.5 10 17.5 Z O10 8 2 2",
        Subtype::Cluster => "O10 5 2.7 2.7 O5 14 2.7 2.7 O15 14 2.7 2.7 M8.7 7.4 L6.3 11.6 M11.3 7.4 L13.7 11.6 M7.7 14 L12.3 14",
        Subtype::Server => "M3 3.5 L17 3.5 L17 9 L3 9 Z M3 11 L17 11 L17 16.5 L3 16.5 Z M6 6.2 L7 6.2 M6 13.7 L7 13.7 M11 6.2 L14.5 6.2 M11 13.7 L14.5 13.7",
        Subtype::ContainerRuntime => "M2.5 5 L17.5 5 L17.5 15 L2.5 15 Z M6 7.5 L6 12.5 M10 7.5 L10 12.5 M14 7.5 L14 12.5",
        Subtype::LoadBalancer => "O4.2 10 1.7 1.7 M6 10 L9 10 M9 4.5 L9 15.5 M9 4.5 L17 4.5 M9 10 L17 10 M9 15.5 L17 15.5 M15 2.5 L17 4.5 L15 6.5 M15 8 L17 10 L15 12 M15 13.5 L17 15.5 L15 17.5",
        Subtype::Firewall => "M2.5 4 L17.5 4 L17.5 16 L2.5 16 Z M2.5 8 L17.5 8 M2.5 12 L17.5 12 M10 4 L10 8 M6 8 L6 12 M14 8 L14 12 M10 12 L10 16",
        Subtype::Dns => "M10 2.5 L10 17.5 M4 4 L14.5 4 L17 6 L14.5 8 L4 8 Z M16 10 L5.5 10 L3 12 L5.5 14 L16 14 Z",
        Subtype::Other => "O10 10 7.5 7.5 O10 10 1 1",
    }
}

/// The lines of an icon.
type Lines = Arc<Vec<Vec<Pt>>>;

/// The lines of an icon, on its grid of 20. Curves and circles are as many short lines as it takes to look round.
pub(super) fn lines_of(path: &'static str) -> Lines {
    static ALL: LazyLock<std::sync::Mutex<HashMap<&'static str, Lines>>> = LazyLock::new(Default::default);
    let mut all = ALL.lock().unwrap_or_else(|e| e.into_inner());
    all.entry(path).or_insert_with(|| Arc::new(parsed(path))).clone()
}

fn parsed(path: &str) -> Vec<Vec<Pt>> {
    let mut out: Vec<Vec<Pt>> = vec![];
    // a letter stands right before its first number
    let mut words: Vec<String> = vec![];
    for w in path.split_whitespace() {
        let (first, rest) = w.split_at(1);
        if first.chars().all(char::is_alphabetic) {
            words.push(first.into());
            words.extend((!rest.is_empty()).then(|| rest.to_string()));
        } else {
            words.push(w.into());
        }
    }
    let number = |i: usize| words.get(i).and_then(|w| w.parse::<f64>().ok()).unwrap_or(0.0);
    let point = |i: usize| [number(i), number(i + 1)];
    let mut i = 0;
    while i < words.len() {
        match words[i].as_str() {
            "M" => {
                out.push(vec![point(i + 1)]);
                i += 3;
            }
            "L" => {
                out.last_mut().into_iter().for_each(|l| l.push(point(i + 1)));
                i += 3;
            }
            "C" => {
                let (b, c, d) = (point(i + 1), point(i + 3), point(i + 5));
                if let Some(l) = out.last_mut() {
                    let a = l[l.len() - 1];
                    let at = |t: f64| {
                        let k = [(1.0 - t).powi(3), 3.0 * (1.0 - t).powi(2) * t, 3.0 * (1.0 - t) * t * t, t.powi(3)];
                        [0, 1].map(|x| k[0] * a[x] + k[1] * b[x] + k[2] * c[x] + k[3] * d[x])
                    };
                    l.extend((1..=10).map(|n| at(f64::from(n) / 10.0)));
                }
                i += 7;
            }
            "O" => {
                let ([x, y], [rx, ry]) = (point(i + 1), point(i + 3));
                out.push((0..=20).map(|n| f64::from(n) * std::f64::consts::TAU / 20.0).map(|a| [x + rx * a.cos(), y + ry * a.sin()]).collect());
                i += 5;
            }
            "Z" => {
                out.last_mut().into_iter().for_each(|l| l.push(l[0]));
                i += 1;
            }
            _ => i += 1,
        }
    }
    out
}

/// How a box is drawn for what kind of an app or a store it is.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Form {
    pub lines: Vec<Vec<Pt>>,
    /// How far what's in the corners has to stay away from the top, and from the left and right.
    pub top: f64,
    pub sides: [f64; 2],
}

/// Half of an ellipse from one point to another that's on a line with it, bulging by `by` to the side.
fn arc(from: Pt, to: Pt, by: f64) -> Vec<Pt> {
    let mid = [(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0];
    let half = [(to[0] - from[0]) / 2.0, (to[1] - from[1]) / 2.0];
    let length = half[0].hypot(half[1]).max(1e-6);
    let side = [-half[1] / length * by, half[0] / length * by];
    (0..=16).map(|n| f64::from(n) * std::f64::consts::PI / 16.0).map(|a| [0, 1].map(|i| mid[i] - half[i] * a.cos() + side[i] * a.sin())).collect()
}

fn ring(x: f64, y: f64, r: f64) -> Vec<Pt> {
    (0..=12).map(|n| f64::from(n) * std::f64::consts::TAU / 12.0).map(|a| [x + r * a.cos(), y + r * a.sin()]).collect()
}

/// The form of a box of this size. Small ones are plain, as there's no room for it.
pub(super) fn form(s: Subtype, [x, y, w, h]: [f64; 4], curve: f64) -> Form {
    let small = w < 130.0 || h < 84.0;
    if small {
        return Form::default();
    }
    let (r, b) = (x + w, y + h);
    let bar = 24.0;
    // how far in the round corner is, so far down
    let cut = |down: f64| if down < curve { curve * (1.0 - (down / curve).sqrt()).powi(2) } else { 0.0 };
    match s {
        Subtype::Database | Subtype::Cache => {
            let at = y + curve * 0.45;
            let across = |at: f64| arc([x + cut(at - y), at], [r - cut(at - y), at], 13.0);
            let mut lines = vec![across(at)];
            if s == Subtype::Cache {
                lines.push(across(at + 7.0));
            }
            let top = at + if s == Subtype::Cache { 20.0 } else { 13.0 } - y;
            Form { lines, top, ..Default::default() }
        }
        Subtype::Queue | Subtype::Topic => {
            let at = r - curve;
            let mut lines = vec![arc([at, y], [at, b], 13.0)];
            if s == Subtype::Topic {
                lines.push(arc([at - 8.0, y], [at - 8.0, b], 13.0));
            }
            let side = curve + 13.0 + if s == Subtype::Topic { 8.0 } else { 0.0 };
            Form { lines, sides: [0.0, side], ..Default::default() }
        }
        Subtype::WebApp => {
            let line = |a: Pt, b: Pt| vec![a, b];
            let mut lines = vec![line([x + cut(bar), y + bar], [r - cut(bar), y + bar])];
            lines.extend((0..3).map(|i| ring(x + 20.0 + 11.0 * f64::from(i), y + bar / 2.0, 3.0)));
            let (l, e) = (x + 58.0, r - 20.0);
            lines.push(vec![[l, y + 6.5], [e, y + 6.5], [e, y + bar - 6.5], [l, y + bar - 6.5], [l, y + 6.5]]);
            Form { lines, top: bar, ..Default::default() }
        }
        Subtype::DesktopApp | Subtype::CommandLine => {
            let mut lines = vec![vec![[x + cut(bar), y + bar], [r - cut(bar), y + bar]]];
            let (c, m) = (3.5, y + bar / 2.0);
            let at = |i: f64| r - 22.0 - 16.0 * i;
            lines.push(vec![[at(2.0) - c, m], [at(2.0) + c, m]]);
            lines.push(vec![[at(1.0) - c, m - c], [at(1.0) + c, m - c], [at(1.0) + c, m + c], [at(1.0) - c, m + c], [at(1.0) - c, m - c]]);
            lines.push(vec![[at(0.0) - c, m - c], [at(0.0) + c, m + c]]);
            lines.push(vec![[at(0.0) + c, m - c], [at(0.0) - c, m + c]]);
            if s == Subtype::CommandLine {
                lines.push(vec![[x + 17.0, m - c], [x + 21.0, m], [x + 17.0, m + c]]);
                lines.push(vec![[x + 24.0, m + c], [x + 31.0, m + c]]);
            }
            Form { lines, top: bar, ..Default::default() }
        }
        Subtype::MobileApp => {
            // a phone on its side
            let (side, m) = (22.0, y + h / 2.0);
            let lines = vec![
                vec![[x + side, y + cut(side)], [x + side, b - cut(side)]],
                vec![[x + side / 2.0, m - 11.0], [x + side / 2.0, m + 11.0]],
                vec![[r - side, y + cut(side)], [r - side, b - cut(side)]],
                ring(r - side / 2.0, m, 5.0),
            ];
            // it's further in than the curve of the corners
            let inner = (side - curve * 0.2).max(0.0);
            Form { lines, sides: [inner, inner], ..Default::default() }
        }
        Subtype::FileStorage => {
            let tab = x + (w * 0.4).min(110.0);
            Form { lines: vec![vec![[tab, y], [tab + 12.0, y + 13.0], [r - cut(13.0), y + 13.0]]], top: 13.0, ..Default::default() }
        }
        _ => Form::default(),
    }
}
