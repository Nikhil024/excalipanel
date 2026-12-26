//! Renders a drawing with every kind of element and style.
//! The images are written to target/ to look at.

use excalidraw_rs::export::{self, Settings};
use excalidraw_rs::model::Scene;
use serde_json::{Value, json};

fn el(kind: &str, x: f64, y: f64, w: f64, h: f64, more: Value) -> Value {
    let mut v = json!({"id": format!("{kind}{x}-{y}"), "type": kind, "x": x, "y": y, "width": w, "height": h, "seed": 1968410350, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "fillStyle": "hachure", "strokeWidth": 2, "strokeStyle": "solid", "roughness": 1, "opacity": 100, "angle": 0});
    v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    v
}

pub fn gallery() -> Scene {
    let mut e = vec![];
    for (i, fill) in ["hachure", "cross-hatch", "zigzag", "solid"].iter().enumerate() {
        let x = i as f64 * 170.0;
        let round = if i % 2 == 0 { json!({"type": 3}) } else { Value::Null };
        e.push(el("rectangle", x, 0.0, 140.0, 90.0, json!({"backgroundColor": "#ffc9c9", "fillStyle": fill, "roundness": round})));
        e.push(el("ellipse", x, 120.0, 140.0, 90.0, json!({"backgroundColor": "#b2f2bb", "fillStyle": fill, "roughness": i % 3})));
        e.push(el("diamond", x, 240.0, 140.0, 90.0, json!({"backgroundColor": "#a5d8ff", "fillStyle": fill, "strokeStyle": (["solid", "dashed", "dotted", "solid"][i]), "roundness": if i % 2 == 0 { json!({"type": 2}) } else { Value::Null }})));
    }
    let heads = ["arrow", "bar", "circle", "circle_outline", "triangle", "triangle_outline", "diamond", "diamond_outline", "cardinality_one", "cardinality_many", "cardinality_one_or_many", "cardinality_exactly_one", "cardinality_zero_or_one", "cardinality_zero_or_many"];
    for (i, h) in heads.iter().enumerate() {
        let (x, y) = ((i % 4) as f64 * 170.0, 370.0 + (i / 4) as f64 * 50.0);
        e.push(el("arrow", x, y, 130.0, 20.0, json!({"points": [[0, 0], [130, 20]], "startArrowhead": null, "endArrowhead": h})));
    }
    e.push(el("arrow", 0.0, 580.0, 200.0, 60.0, json!({"points": [[0, 0], [100, 60], [200, 0]], "endArrowhead": "arrow", "roundness": {"type": 2}, "boundElements": [{"id": "label", "type": "text"}]})));
    e.push(el("text", 70.0, 610.0, 60.0, 25.0, json!({"id": "label", "text": "label", "containerId": "arrow0-580", "fontSize": 20, "fontFamily": 5, "textAlign": "center"})));
    e.push(el("arrow", 250.0, 580.0, 160.0, 60.0, json!({"points": [[0, 0], [80, 0], [80, 60], [160, 60]], "elbowed": true, "endArrowhead": "arrow"})));
    e.push(el("line", 450.0, 570.0, 120.0, 80.0, json!({"points": [[0, 0], [120, 20], [60, 80], [0, 0]], "backgroundColor": "#ffec99", "fillStyle": "solid"})));
    let wave: Vec<_> = (0..60).map(|i| [i as f64 * 3.0, 20.0 * (i as f64 / 5.0).sin()]).collect();
    e.push(el("freedraw", 0.0, 700.0, 177.0, 40.0, json!({"points": wave, "simulatePressure": true, "pressures": []})));
    e.push(el("freedraw", 220.0, 700.0, 177.0, 40.0, json!({"points": wave, "strokeWidth": 1, "strokeOptions": {"variability": "constant", "streamline": 0.5}, "strokeColor": "#e03131"})));
    e.push(el("ellipse", 450.0, 670.0, 80.0, 80.0, json!({"arc": {"start": 0.5, "sweep": 4.0}, "backgroundColor": "#d0bfff", "fillStyle": "solid"})));
    for (i, (font, text)) in [(5, "Hand-drawn Žluťoučký"), (6, "Normal Привет"), (8, "Code fn main()"), (1, "Virgil"), (7, "Lilita"), (2, "Arial مرحبا"), (5, "漢字 🙂 日本"), (5, "👩‍💻 👍🏽 ❤️ 🇫🇷 1️⃣ 🫠")].iter().enumerate() {
        e.push(el("text", 700.0, i as f64 * 40.0, 200.0, 25.0, json!({"text": text, "fontSize": 24, "fontFamily": font})));
    }
    e.push(el("rectangle", 720.0, 330.0, 140.0, 90.0, json!({"angle": 0.5, "backgroundColor": "#1971c2", "fillStyle": "solid", "opacity": 40})));
    e.push(el("stickynote", 720.0, 480.0, 100.0, 100.0, json!({"backgroundColor": "#ffdf6b"})));
    e.push(el("embeddable", 850.0, 480.0, 120.0, 100.0, json!({"link": "https://example.com"})));
    e.push(el("frame", 720.0, 640.0, 150.0, 90.0, json!({"id": "frame", "name": "My frame"})));
    e.push(el("ellipse", 820.0, 660.0, 100.0, 50.0, json!({"frameId": "frame", "backgroundColor": "#ff8787"})));
    let text = json!({"type": "excalidraw", "version": 2, "elements": e, "appState": {"viewBackgroundColor": "#ffffff"}, "files": {}}).to_string();
    Scene::parse(&text).unwrap()
}

#[test]
fn renders_png_and_svg_alike() {
    let s = gallery();
    let dir = env!("CARGO_TARGET_TMPDIR");
    for dark in [false, true] {
        let set = Settings { scale: 1.5, dark, ..Default::default() };
        let png = export::png(&s.elements, &s.files, s.background(), &set).unwrap();
        let svg = export::svg(&s.elements, &s.files, s.background(), &set).unwrap();
        std::fs::write(format!("{dir}/gallery-{dark}.png"), &png).unwrap();
        std::fs::write(format!("{dir}/gallery-{dark}.svg"), &svg).unwrap();

        // an independent renderer has to see the same picture in the SVG
        let tree = resvg::usvg::Tree::from_str(&svg, &Default::default(), &Default::default()).expect("valid SVG");
        let ours = tiny_skia::Pixmap::decode_png(&png).unwrap();
        let mut theirs = resvg::tiny_skia::Pixmap::new(ours.width(), ours.height()).unwrap();
        resvg::render(&tree, Default::default(), &mut theirs.as_mut());
        let differing = ours
            .data()
            .as_chunks::<4>()
            .0
            .iter()
            .zip(theirs.data().as_chunks::<4>().0)
            .filter(|(a, b)| a.iter().zip(*b).any(|(x, y)| x.abs_diff(*y) > 60))
            .count();
        let share = differing as f64 / (ours.width() * ours.height()) as f64;
        assert!(share < 0.002, "{:.3}% of pixels differ", share * 100.0);
    }
}

#[test]
fn saving_keeps_what_was_loaded() {
    let s = gallery();
    let again = Scene::parse(&s.to_file()).unwrap();
    assert_eq!(s.elements, again.elements);
    let odd = r##"{"type":"excalidraw","version":2,"elements":[
        {"id":"a","type":"hologram","x":1,"y":2,"width":3,"height":4,"depth":9},
        {"id":"b","type":"arrow","x":0,"y":0,"width":5,"height":5,"points":[[0,0],[5,5]],"endArrowhead":null,"customData":{"k":1}},
        {"id":"c","type":"arrow","x":0,"y":0,"width":5,"height":5,"points":[[0,0],[5,5]]},
        {"id":"d","type":"rectangle","isDeleted":true}]}"##;
    let s = Scene::parse(odd).unwrap();
    assert_eq!(s.elements.len(), 3, "deleted elements are dropped");
    let v: Value = serde_json::from_str(&s.to_file()).unwrap();
    assert_eq!(v["elements"][0]["type"], "hologram");
    assert_eq!(v["elements"][0]["depth"], 9);
    assert_eq!(v["elements"][1]["customData"]["k"], 1);
    assert!(v["elements"][1].as_object().unwrap()["endArrowhead"].is_null());
    assert_eq!(v["elements"][2]["endArrowhead"], "arrow");
    assert!(Scene::parse("{}").is_err() && Scene::parse("nonsense").is_err());
}
