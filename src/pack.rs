//! Fits the hand to the active resource packs: reads an item's model, follows its
//! parents, and finds where the handle ends up on screen. No game types.
use crate::rig::{self, Kind, V};

/// Just enough JSON for model files.
#[derive(Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f32),
    Str(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}

impl Json {
    pub fn parse(text: &str) -> Option<Json> {
        let mut p = Parser { s: text.trim_start_matches('\u{feff}').as_bytes(), i: 0 };
        p.value(0)
    }
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Map(m) => m.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn text(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn list(&self) -> &[Json] {
        match self {
            Json::List(l) => l,
            _ => &[],
        }
    }
    fn num(&self) -> Option<f32> {
        match self {
            Json::Num(n) => Some(*n),
            _ => None,
        }
    }
    fn vector(&self) -> Option<V> {
        match self.list() {
            [a, b, c] => Some([a.num()?, b.num()?, c.num()?]),
            _ => None,
        }
    }
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn peek(&mut self) -> Option<u8> {
        while self.s.get(self.i).is_some_and(|c| c.is_ascii_whitespace()) {
            self.i += 1;
        }
        self.s.get(self.i).copied()
    }
    fn eat(&mut self, c: u8) -> bool {
        let found = self.peek() == Some(c);
        self.i += usize::from(found);
        found
    }
    fn value(&mut self, depth: u32) -> Option<Json> {
        if depth > 32 {
            return None;
        }
        match self.peek()? {
            b'"' => self.string().map(Json::Str),
            b'[' => {
                self.i += 1;
                let mut list = Vec::new();
                while !self.eat(b']') {
                    list.push(self.value(depth + 1)?);
                    self.eat(b',');
                }
                Some(Json::List(list))
            }
            b'{' => {
                self.i += 1;
                let mut map = Vec::new();
                while !self.eat(b'}') {
                    let key = self.string()?;
                    if !self.eat(b':') {
                        return None;
                    }
                    map.push((key, self.value(depth + 1)?));
                    self.eat(b',');
                }
                Some(Json::Map(map))
            }
            _ => {
                let start = self.i;
                while self.s.get(self.i).is_some_and(|c| c.is_ascii_alphanumeric() || b"+-.".contains(c)) {
                    self.i += 1;
                }
                match std::str::from_utf8(&self.s[start..self.i]).ok()? {
                    "true" => Some(Json::Bool(true)),
                    "false" => Some(Json::Bool(false)),
                    "null" => Some(Json::Null),
                    n => n.parse().ok().map(Json::Num),
                }
            }
        }
    }
    fn string(&mut self) -> Option<String> {
        if !self.eat(b'"') {
            return None;
        }
        let mut out = Vec::new();
        loop {
            let c = *self.s.get(self.i)?;
            self.i += 1;
            match c {
                b'"' => return String::from_utf8(out).ok(),
                b'\\' => {
                    let e = *self.s.get(self.i)?;
                    self.i += 1;
                    // Model names need no other escapes; \u is skipped.
                    match e {
                        b'u' => self.i += 4,
                        b'n' | b't' | b'r' | b'b' | b'f' => out.push(b' '),
                        _ => out.push(e),
                    }
                }
                _ => out.push(c),
            }
        }
    }
}

/// The model an item definition draws in the right hand, at rest.
pub fn model_of(definition: &Json) -> Option<&str> {
    fn walk(node: &Json, depth: u32) -> Option<&str> {
        if depth > 12 {
            return None;
        }
        let kind = node.get("type")?.text()?;
        match kind.rsplit(':').next()? {
            "model" => node.get("model")?.text(),
            "special" => node.get("base")?.text(),
            "composite" => walk(node.get("models")?.list().first()?, depth + 1),
            "condition" => walk(node.get("on_false")?, depth + 1),
            "select" => {
                // Packs often show a flat picture in menus and the 3D model in hand.
                let cases = node.get("cases").map_or(&[][..], Json::list);
                let held = cases.iter().find(|c| {
                    let when = c.get("when");
                    let is = |w: &Json| w.text() == Some("firstperson_righthand");
                    when.is_some_and(|w| is(w) || w.list().iter().any(is))
                });
                let by_view = node.get("property")?.text()?.ends_with("display_context");
                let pick = match (by_view, held) {
                    (true, Some(c)) => c.get("model"),
                    _ => node.get("fallback").or_else(|| cases.first()?.get("model")),
                };
                walk(pick?, depth + 1)
            }
            "range_dispatch" => {
                let first = || node.get("entries")?.list().first()?.get("model");
                walk(node.get("fallback").or_else(first)?, depth + 1)
            }
            _ => None,
        }
    }
    walk(definition.get("model")?, 0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Display {
    pub translation: V,
    pub rotation: V,
    pub scale: V,
}

const NO_DISPLAY: Display = Display { translation: [0.0; 3], rotation: [0.0; 3], scale: [1.0; 3] };

/// A model as far as holding it goes.
#[derive(Default)]
pub struct Model {
    pub right: Option<Display>,
    pub left: Option<Display>,
    /// Points spread through the model's boxes, in pixels. Empty for a flat picture.
    pub points: Vec<V>,
}

fn display(node: &Json) -> Display {
    let read = |key: &str, d: V| node.get(key).and_then(Json::vector).unwrap_or(d);
    Display {
        translation: read("translation", [0.0; 3]).map(|v| v.clamp(-80.0, 80.0)),
        rotation: read("rotation", [0.0; 3]),
        scale: read("scale", [1.0; 3]).map(|v| v.clamp(-4.0, 4.0)),
    }
}

/// The corners and inner points of every box, with each box's own turn applied.
fn sample(elements: &Json) -> Vec<V> {
    let boxes = elements.list();
    // Coarser for very detailed models.
    let gap = if boxes.len() > 120 { 6.0 } else { 1.5 };
    let mut out = Vec::new();
    for e in boxes.iter().take(600) {
        let (Some(from), Some(to)) = (e.get("from").and_then(Json::vector), e.get("to").and_then(Json::vector)) else {
            continue;
        };
        let turn = e.get("rotation").and_then(|r| {
            let origin = r.get("origin").and_then(Json::vector).unwrap_or([8.0; 3]);
            let axis = match r.get("axis")?.text()? {
                "x" => 0,
                "y" => 1,
                _ => 2,
            };
            Some((origin, axis, r.get("angle").and_then(Json::num)?))
        });
        // Points about `gap` pixels apart, so long boxes are covered too.
        let n: [usize; 3] = std::array::from_fn(|a| (((to[a] - from[a]).abs() / gap) as usize + 2).min(20));
        for i in 0..n[0] * n[1] * n[2] {
            if out.len() >= 40_000 {
                return out;
            }
            let k = [i % n[0], i / n[0] % n[1], i / (n[0] * n[1])];
            let mut p: V = std::array::from_fn(|a| from[a] + (to[a] - from[a]) * k[a] as f32 / (n[a] - 1) as f32);
            if let Some((origin, axis, angle)) = turn {
                let q = rig::rotate(std::array::from_fn(|a| p[a] - origin[a]), axis, angle);
                p = std::array::from_fn(|a| q[a] + origin[a]);
            }
            out.push(p);
        }
    }
    out
}

/// Reads a model and its parents. `open` returns the text of a resource such as
/// `minecraft:models/item/stick.json`.
pub fn load(model: &str, open: &dyn Fn(&str) -> Option<String>) -> Model {
    let mut out = Model::default();
    let mut name = model.to_owned();
    for _ in 0..10 {
        let (space, path) = name.split_once(':').unwrap_or(("minecraft", &name));
        let Some(json) = open(&format!("{space}:models/{path}.json")).and_then(|t| Json::parse(&t)) else {
            break;
        };
        if let Some(d) = json.get("display") {
            out.right = out.right.or_else(|| d.get("firstperson_righthand").map(display));
            out.left = out.left.or_else(|| d.get("firstperson_lefthand").map(display));
        }
        if out.points.is_empty() {
            if let Some(elements) = json.get("elements") {
                out.points = sample(elements);
            }
        }
        match json.get("parent").and_then(Json::text) {
            Some(parent) => name = parent.to_owned(),
            None => break,
        }
    }
    out
}

/// Where a model pixel ends up under a display transform, mirrored for the left
/// hand as the game does it.
fn place(d: Display, left: bool, pixel: V) -> V {
    let p: V = std::array::from_fn(|i| (pixel[i] / 16.0 - 0.5) * d.scale[i]);
    let flip = if left { -1.0 } else { 1.0 };
    let p = rig::rotate(p, 2, d.rotation[2] * flip);
    let p = rig::rotate(rig::rotate(p, 1, d.rotation[1] * flip), 0, d.rotation[0]);
    [p[0] + flip * d.translation[0] / 16.0, p[1] + d.translation[1] / 16.0, p[2] + d.translation[2] / 16.0]
}

/// The grip for this model, in the form [`rig::grip`] uses (x for the right hand,
/// mirrored by the caller for the left). `None` keeps the built-in one.
pub fn grip(model: &Model, kind: Kind, left: bool) -> Option<V> {
    let d = if left { model.left.or(model.right) } else { model.right };
    if matches!(kind, Kind::Block | Kind::Hanging | Kind::Shield | Kind::Untouched) {
        return None;
    }
    let pixel = rig::grip_pixel(kind);
    let at = if model.points.is_empty() {
        // A flat picture: the same spot on it, under the pack's own transform.
        place(d?, left, pixel?)
    } else {
        let d = d.unwrap_or(NO_DISPLAY);
        let seen: Vec<V> = model.points.iter().map(|&p| place(d, left, p)).collect();
        if matches!(kind, Kind::Bow | Kind::Crossbow) {
            // The part of the model nearest where the handle is on the vanilla one.
            let want = pixel?;
            let far = |p: &V| (p[0] - want[0]).powi(2) + (p[1] - want[1]).powi(2) + (p[2] - want[2]).powi(2) * 0.1;
            place(d, left, *model.points.iter().min_by(|a, b| far(a).total_cmp(&far(b)))?)
        } else {
            // Held things point up out of the fist: take a slice near the bottom.
            let low = seen.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
            let high = seen.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
            let slice = |p: &&V| p[1] >= low + (high - low) * 0.08 && p[1] <= low + (high - low) * 0.30;
            let count = seen.iter().filter(slice).count();
            if count == 0 {
                return None;
            }
            let sum = seen.iter().filter(slice).fold([0.0; 3], |a: V, p| std::array::from_fn(|i| a[i] + p[i]));
            sum.map(|v| v / count as f32)
        }
    };
    // A wild transform would throw the arm off the screen.
    at.iter().all(|v| v.is_finite() && v.abs() < 1.2)
        .then(|| [if left { -at[0] } else { at[0] }, at[1], at[2]])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(list: &[(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        let list = list.to_vec();
        move |name| list.iter().find(|f| f.0 == name).map(|f| f.1.to_owned())
    }

    #[test]
    fn a_pack_definition_picks_the_model_in_hand() {
        let j = Json::parse(r#"{"model":{"type":"minecraft:select","property":"minecraft:display_context",
            "cases":[{"when":["gui","ground"],"model":{"type":"minecraft:model","model":"a:flat"}}],
            "fallback":{"type":"minecraft:model","model":"a:solid"}}}"#).unwrap();
        assert_eq!(model_of(&j), Some("a:solid"));
        let bow = Json::parse(r#"{"model":{"type":"condition","on_false":{"type":"model","model":"item/bow"}}}"#).unwrap();
        assert_eq!(model_of(&bow), Some("item/bow"));
        assert!(Json::parse("{\"a\":").is_none());
    }

    #[test]
    fn a_three_d_sword_is_held_near_its_bottom() {
        let open = files(&[
            ("p:models/item/sword.json", r#"{"parent":"p:item/base","elements":[{"from":[7,0,7],"to":[9,20,9]}]}"#),
            ("p:models/item/base.json", r#"{"display":{"firstperson_righthand":{"translation":[0,4,0],"scale":[0.5,0.5,0.5]}}}"#),
        ]);
        let m = load("p:item/sword", &open);
        let at = grip(&m, Kind::Sword, false).unwrap();
        // The sword runs from y = 0 to 0.625 above the anchor.
        assert!(at[0].abs() < 1e-3 && at[1] > 0.07 && at[1] < 0.17, "{at:?}");
        let other = grip(&m, Kind::Sword, true).unwrap();
        assert!((other[1] - at[1]).abs() < 1e-3);
    }

    #[test]
    fn the_vanilla_models_keep_the_built_in_grip() {
        let open = files(&[
            ("minecraft:models/item/stick.json", r#"{"parent":"item/handheld"}"#),
            ("minecraft:models/item/handheld.json", r#"{"display":{"firstperson_righthand":
                {"rotation":[0,-90,25],"translation":[1.13,3.2,1.13],"scale":[0.68,0.68,0.68]}}}"#),
        ]);
        let at = grip(&load("minecraft:item/stick", &open), Kind::Sword, false).unwrap();
        let built = rig::grip(Kind::Sword);
        assert!((0..3).all(|i| (at[i] - built[i]).abs() < 1e-3), "{at:?} {built:?}");
        assert!(grip(&Model::default(), Kind::Sword, false).is_none());
    }
}
