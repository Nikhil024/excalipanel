//! Values that go from one to another in some time. The time is egui's, so a test knows exactly what's there at each moment.

use std::collections::HashMap;

/// How something goes from 0 to 1 while the time does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curve {
    /// Starts and ends gently, for what goes somewhere.
    Both,
    /// Starts at once and ends gently, for what appears.
    Out,
}

impl Curve {
    pub fn at(self, u: f64) -> f64 {
        let u = u.clamp(0.0, 1.0);
        match self {
            Curve::Both if u < 0.5 => 4.0 * u * u * u,
            Curve::Both => 1.0 - (2.0 - 2.0 * u).powi(3) / 2.0,
            Curve::Out => 1.0 - (1.0 - u).powi(3),
        }
    }
}

/// A stretch of time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub start: f64,
    pub length: f64,
}

impl Span {
    /// How much of it is over, from 0 to 1.
    pub fn at(&self, now: f64) -> f64 {
        if self.length <= 0.0 { 1.0 } else { ((now - self.start) / self.length).clamp(0.0, 1.0) }
    }

    pub fn is_over(&self, now: f64) -> bool {
        now >= self.start + self.length
    }
}

#[derive(Clone, Copy, Debug)]
struct Ease {
    from: f64,
    to: f64,
    span: Span,
    curve: Curve,
}

impl Ease {
    fn at(&self, now: f64) -> f64 {
        if self.span.is_over(now) {
            self.to
        } else {
            // one that only starts later waits where it is
            self.from + (self.to - self.from) * self.curve.at(self.span.at(now))
        }
    }
}

/// Values by a key. One that's sent elsewhere on its way goes on from where it is.
#[derive(Default)]
pub struct Values(HashMap<String, Ease>);

impl Values {
    /// Sends a value somewhere, and gives where it is now. One that isn't known yet starts at `first`.
    pub fn send(&mut self, key: &str, first: f64, to: f64, now: f64, length: f64, curve: Curve) -> f64 {
        match self.0.get_mut(key) {
            Some(e) if e.to == to => {}
            Some(e) => *e = Ease { from: e.at(now), to, span: Span { start: now, length }, curve },
            None => {
                // nothing is kept for what's where it would be anyway
                if first == to {
                    return to;
                }
                self.0.insert(key.into(), Ease { from: first, to, span: Span { start: now, length }, curve });
            }
        }
        self.0[key].at(now)
    }

    /// Where a value is, or `first` if it's not known.
    pub fn get(&self, key: &str, first: f64, now: f64) -> f64 {
        self.0.get(key).map_or(first, |e| e.at(now))
    }

    /// Has it be there, without going there.
    pub fn put(&mut self, key: &str, v: f64) {
        self.0.insert(key.into(), Ease { from: v, to: v, span: Span { start: 0.0, length: 0.0 }, curve: Curve::Out });
    }

    pub fn knows(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }

    pub fn is_moving(&self, now: f64) -> bool {
        self.0.values().any(|e| !e.span.is_over(now))
    }

    /// Lets go of those that arrived and that nobody asks for.
    pub fn drop_if(&mut self, now: f64, f: impl Fn(&str, f64) -> bool) {
        self.0.retain(|k, e| !(e.span.is_over(now) && f(k, e.to)));
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_go_where_they_are_sent() {
        let mut v = Values::default();
        assert_eq!(v.send("a", 0.0, 100.0, 10.0, 0.4, Curve::Both), 0.0);
        assert!((v.get("a", 0.0, 10.1) - 6.25).abs() < 1e-9);
        assert!((v.get("a", 0.0, 10.2) - 50.0).abs() < 1e-9);
        assert!((v.get("a", 0.0, 10.3) - 93.75).abs() < 1e-9);
        assert_eq!(v.get("a", 0.0, 10.4), 100.0);
        assert!(v.is_moving(10.39) && !v.is_moving(10.4));
        // sending it there again isn't a new start
        v.send("a", 0.0, 100.0, 10.3, 0.4, Curve::Both);
        assert_eq!(v.get("a", 0.0, 10.4), 100.0);
    }

    #[test]
    fn a_value_goes_on_from_where_it_is() {
        let mut v = Values::default();
        v.send("a", 0.0, 100.0, 0.0, 1.0, Curve::Both);
        assert!((v.send("a", 0.0, 0.0, 0.5, 1.0, Curve::Out) - 50.0).abs() < 1e-9, "no jump");
        assert!((v.get("a", 0.0, 1.0) - 50.0 * 0.125).abs() < 1e-9);
        assert_eq!(v.get("a", 0.0, 1.5), 0.0);
        v.drop_if(1.5, |_, to| to == 0.0);
        assert!(v.is_empty());
        assert_eq!(v.send("b", 1.0, 1.0, 2.0, 1.0, Curve::Out), 1.0);
        assert!(v.is_empty(), "nothing is kept for what stays");
    }

    #[test]
    fn curves_start_at_0_and_end_at_1() {
        for c in [Curve::Both, Curve::Out] {
            assert_eq!((c.at(0.0), c.at(1.0), c.at(-3.0), c.at(9.0)), (0.0, 1.0, 0.0, 1.0));
            assert!((0..100).all(|i| c.at(i as f64 / 100.0) < c.at((i + 1) as f64 / 100.0)));
        }
        assert_eq!(Curve::Both.at(0.5), 0.5);
    }
}
