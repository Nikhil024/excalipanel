//! Pictures of diagrams, and reports: what's in them, and what mustn't be.

mod support;
use excalidraw_rs::architecture::overlay::{About, Facet, Overlay};
use excalidraw_rs::architecture::picture::{self, Look, Shown};
use excalidraw_rs::architecture::report::{Report, report};
use excalidraw_rs::architecture::report_pdf;
use excalidraw_rs::architecture_ui::{Format, Giving, example};
use excalidraw_rs::embed;
use excalidraw_rs::export::Paper;
use std::collections::BTreeSet;
use std::process::Command as Run;
use support::*;

fn tag(m: &Model, name: &str) -> Facet {
    Facet::new(About::Tag, &m.tags.values().find(|t| t.name == name).unwrap().id)
}

fn of<'a>(m: &'a Model, name: &str) -> &'a Arc<Diagram> {
    m.diagrams.values().find(|d| d.name == name).unwrap()
}

/// The example with ids that are the same each time, so that its lines are too.
fn fixed() -> Project {
    Project::parse(include_str!("../assets/architecture/checkout.excalipanel")).unwrap()
}

fn pixels(png: &[u8]) -> image::RgbaImage {
    image::load_from_memory(png).unwrap().into_rgba8()
}

/// X08: in light and dark, at two sizes, as it was when these were looked at. `UPDATE_GOLDEN=1` writes them again.
#[test]
fn pictures_look_as_they_should() {
    let p = fixed();
    let d = &p.model.diagrams["inside"];
    let overlay = Overlay { hide: [tag(&p.model, "Single point of failure")].into(), focus: [Facet::new(About::Team, "team-payments")].into(), ..Default::default() };
    let s = picture::picture(&p.model, d, &p.files, &Shown { overlay, ..Default::default() });
    for (dark, width) in [(false, 480.0), (false, 960.0), (true, 480.0), (true, 960.0)] {
        let png = picture::png(&s, &Look { dark, width, ..Default::default() }).unwrap();
        let name = format!("tests/data/architecture/export/{}-{width}.png", if dark { "dark" } else { "light" });
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::write(&path, &png).unwrap();
        }
        let (now, was) = (pixels(&png), pixels(&std::fs::read(&path).unwrap()));
        assert_eq!((now.dimensions(), now.width()), (was.dimensions(), width as u32));
        let far = now.pixels().zip(was.pixels()).filter(|(a, b)| a.0.iter().zip(b.0).any(|(a, b)| a.abs_diff(b) > 24)).count();
        assert!(far * 500 < (now.width() * now.height()) as usize, "{path:?}: {far} pixels differ");
    }
}

/// X08: what's hidden is in no part of a picture, whether that can be edited or not.
#[test]
fn whatever_is_hidden_doesnt_leak() {
    let mut p = example();
    let m = p.model.clone();
    // names that are found if they're anywhere
    let id = |n: &str| m.objects.values().find(|o| o.name == n).unwrap().id.clone();
    let (db, events) = (id("Orders DB"), id("Order events"));
    for (o, n) in [(&db, "Zebrafish"), (&events, "Quokkaland")] {
        let mut x = (*p.model.objects[o]).clone();
        x.name = n.into();
        x.description = format!("About {n}");
        if n == "Quokkaland" {
            x.tags = vec![tag(&m, "Single point of failure").value];
        }
        p.model.objects.insert(o.clone(), Arc::new(x));
    }
    let m = &p.model;
    let d = of(m, "Inside the shop");
    let hide = Shown { overlay: Overlay { hide: [tag(m, "Single point of failure")].into(), ..Default::default() }, ..Default::default() };
    let all = picture::picture(m, d, &p.files, &Shown::default());
    let some = picture::picture(m, d, &p.files, &hide);
    assert!(all.to_file().contains("Zebrafish") && all.to_file().contains("Quokkaland"), "else this test shows nothing");
    let secret = |t: &str| ["Zebrafish", "Quokkaland", "Reads and writes", db.as_str(), events.as_str()].into_iter().find(|s| t.contains(s)).map(String::from);
    assert_eq!(secret(&some.to_file()), None);
    for editable in [false, true] {
        let look = Look { width: 700.0, editable, ..Default::default() };
        let svg = picture::svg(&some, &look).unwrap();
        assert_eq!(secret(&svg), None);
        let png = picture::png(&some, &look).unwrap();
        assert_eq!(secret(&String::from_utf8_lossy(&png)), None);
        for picture in [svg.as_bytes(), &png] {
            let inside = embed::drawing(picture);
            assert_eq!(inside.is_some(), editable, "only if it's asked for");
            assert_eq!(inside.and_then(|t| secret(&t)), None);
        }
        // not even without the drawing in it, as names are only shapes there
        assert!(editable || !svg.contains("Orders API"));
    }
    // nothing leads to what isn't there
    let ids: BTreeSet<&str> = some.elements.iter().map(|e| e.id.as_str()).collect();
    for e in &some.elements {
        assert!(e.bound_elements.iter().flatten().all(|b| ids.contains(b.id.as_str())));
        assert!([&e.start_binding, &e.end_binding].into_iter().flatten().all(|b| ids.contains(b.element_id.as_str())));
    }
}

/// X08: pictures that are too large are refused, and that takes no memory.
#[test]
fn sizes_have_an_end() {
    let p = example();
    let s = picture::picture(&p.model, of(&p.model, "Business"), &p.files, &Shown::default());
    for width in [0.0, 5.0, 90_000.0, f64::NAN, f64::INFINITY] {
        let look = Look { width, ..Default::default() };
        assert_eq!(picture::png(&s, &look).unwrap_err(), picture::TOO_LARGE, "{width}");
    }
    assert!(picture::png(&s, &Look { width: 64.0, ..Default::default() }).is_ok());
    let empty = picture::picture(&p.model, &Diagram::default(), &p.files, &Shown::default());
    assert!(picture::png(&empty, &Look::default()).is_err());
}

/// X08 and W09: with a path, only what's told on the way over it is clear, with the numbers of these steps.
#[test]
fn a_flow_is_shown_on_its_diagram() {
    let p = example();
    let m = &p.model;
    let f = m.flows.values().find(|f| f.name == "Place an order").unwrap();
    let paths: Vec<Id> = f.steps.iter().flat_map(|s| s.paths()).map(|p| p.id.clone()).collect();
    let d = of(m, "Inside the shop");
    let look = |path: Option<Id>| {
        let s = picture::picture(m, d, &p.files, &Shown { flow: Some(f.id.clone()), path, ..Default::default() });
        let clear: BTreeSet<String> = d.placements.values().filter(|x| s.elements.iter().any(|e| e.id == x.id && e.opacity > 90.0)).map(|x| m.objects[&x.object].name.clone()).collect();
        let mut numbers: Vec<String> = s.elements.iter().filter(|e| e.id.ends_with("-number")).map(|e| e.source_text().into()).collect();
        numbers.sort();
        (clear.into_iter().collect::<Vec<_>>().join(", "), numbers)
    };
    assert_eq!(look(Some(paths[0].clone())), ("Mail service, Orders API, Orders DB, Receipts worker, Shopper, Web shop".into(), ["2", "3", "4a.1", "4a.2", "4a.3"].map(String::from).to_vec()));
    assert_eq!(look(Some(paths[1].clone())), ("Orders API, Shopper, Web shop".into(), ["2", "3, 4b.1"].map(String::from).to_vec()));
    assert_eq!(look(None).1, ["2", "3, 4b.1", "4a.1", "4a.2", "4a.3"]);
}

/// Odd names and texts, in all sorts of writing.
fn odd() -> Project {
    let mut p = example();
    let m = &mut p.model;
    let id = |m: &Model, n: &str| m.objects.values().find(|o| o.name == n).unwrap().id.clone();
    let change = |m: &mut Model, n: &str, f: &dyn Fn(&mut Object)| {
        let i = id(m, n);
        let mut o = (*m.objects[&i]).clone();
        f(&mut o);
        m.objects.insert(i, Arc::new(o));
    };
    change(m, "Orders API", &|o| {
        o.description = "Raw <script>alert(1)</script> and <img src=x onerror=alert(2)> stay text.\n\n# A heading\n\n- [Runbook](https://example.com/run?a=1&b=2)\n- [Bad](javascript:alert(3))\n- [Mine](file:///home/ann/secret.txt)\n- Mail ann@example.com\n\n```\n<b>code</b> `tick`\n```\n\n> Quoted *softly*".into();
        o.links = vec![Link { id: "l".into(), name: "Status \"page\"".into(), url: "https://example.com/\"onmouseover=x".into(), ..Default::default() }];
    });
    change(m, "Web shop", &|o| o.name = "<b>Web</b> | *shop* [1](#x)".into());
    change(m, "Receipts worker", &|o| o.name = "Orders API".into());
    p
}

fn made(p: &Project, scope: &Scope, redact: bool) -> Report {
    report(&p.model, &Graph::new(&p.model), scope, redact).unwrap()
}

/// All targets of links within, and all places that there are.
fn anchors(html: &str) -> (BTreeSet<String>, Vec<String>) {
    let after = |mark: &str| -> Vec<String> { html.split(mark).skip(1).map(|s| s.split('"').next().unwrap().to_string()).collect() };
    let ids: Vec<String> = after(" id=\"");
    assert_eq!(ids.len(), ids.iter().collect::<BTreeSet<_>>().len(), "no place is there twice");
    (ids.into_iter().collect(), after("href=\"#"))
}

/// X09: the same is in all formats, what's linked is there, and nothing that was written does anything.
#[test]
fn reports_say_the_same_in_every_format() {
    let p = odd();
    let m = &p.model;
    let shop = m.objects.values().find(|o| o.name == "Shop").unwrap();
    let scopes = [
        Scope::Landscape,
        Scope::Domain(shop.domain.clone()),
        Scope::Object(shop.id.clone()),
        Scope::Diagram(of(m, "Business").id.clone()),
        Scope::Flow(m.flows.values().find(|f| f.name == "Pay").unwrap().id.clone()),
    ];
    for scope in &scopes {
        let r = made(&p, scope, true);
        let s = excalidraw_rs::architecture::select(m, scope).unwrap();
        let wanted = s.objects.len() + s.connections.len() + s.diagrams.len() + s.flows.len();
        assert_eq!(r.records().len(), wanted, "{scope:?}");
        let (html, md, llms) = (r.html(m, &p.files), r.markdown(), r.llms());
        let (places, links) = anchors(&html);
        assert_eq!(places.len(), wanted);
        assert!(links.iter().all(|l| places.contains(l)), "{scope:?}");
        // the same places in Markdown
        let marks: BTreeSet<String> = md.split("<a id=\"").skip(1).map(|s| s.split('"').next().unwrap().to_string()).collect();
        assert_eq!(marks, places);
        for l in md.split("](#").skip(1).map(|s| s.split(')').next().unwrap()).filter(|l| *l != "x") {
            assert!(places.contains(l), "{l}");
        }
        assert_eq!(llms.lines().filter(|l| l.starts_with("- ")).count(), wanted + r.outside.iter().map(|o| &o.2).collect::<BTreeSet<_>>().len(), "{:?} {scope:?}", r.outside);
        // whoever isn't in it isn't named, unless something leads there
        let named: BTreeSet<&str> = r.outside.iter().map(|o| o.2.as_str()).collect();
        for o in m.objects.values().filter(|o| o.kind != ObjectKind::Root && !s.objects.contains(&o.id) && !named.contains(o.name.as_str())) {
            let shown = m.objects.values().any(|x| x.name.contains(&o.name) && x.id != o.id && (s.objects.contains(&x.id) || named.contains(x.name.as_str())));
            let said = |t: &str| t.contains(&o.name);
            assert!(shown || !said(&md) && !said(&llms) && !said(&html), "{} in {scope:?}", o.name);
        }
        for t in [&html, &md] {
            assert!(!t.contains("<script") && !t.contains("<img src=x") && !t.contains("javascript:") && !t.contains("ann@example") && !t.contains("/home/ann"), "{scope:?}");
        }
        assert!(!html.contains("<b>Web</b>") && !html.contains("\"onmouseover"));
    }
    let md = made(&p, &Scope::Landscape, true).markdown();
    assert!(md.contains("&lt;script\\>") && md.contains("[Runbook](https://example.com/run?a=1&b=2)"), "{md}");
    // that's how a reader of Markdown sees it: as text
    let names: Vec<String> = excalidraw_rs::architecture::markdown::parse(&md).iter().map(|b| format!("{b:?}")).filter(|b| b.starts_with("Heading") && b.contains("Web")).collect();
    assert!(!names.is_empty(), "{names:?}");
    if let Some(dir) = std::env::var_os("EXCALIPANEL_SHOTS") {
        let r = report(&fixed().model, &Graph::new(&fixed().model), &Scope::Landscape, true).unwrap();
        std::fs::write(std::path::Path::new(&dir).join("report.html"), r.html(&fixed().model, &fixed().files)).unwrap();
        std::fs::write(std::path::Path::new(&dir).join("report.md"), r.markdown()).unwrap();
        std::fs::write(std::path::Path::new(&dir).join("llms.txt"), r.llms()).unwrap();
    }
}

fn text_of(pdf: &[u8], name: &str) -> Option<(String, usize)> {
    let dir = folder("pdf");
    let file = dir.join(format!("{name}.pdf"));
    std::fs::write(&file, pdf).unwrap();
    if let Some(d) = std::env::var_os("EXCALIPANEL_SHOTS") {
        std::fs::copy(&file, std::path::Path::new(&d).join(format!("{name}.pdf"))).unwrap();
    }
    // the program of Poppler, if it's there
    let out = Run::new("pdftotext").args(["-layout", "-enc", "UTF-8"]).arg(&file).arg("-").output().ok()?;
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    let s = String::from_utf8(out.stdout).unwrap();
    let pages = s.matches('\u{c}').count();
    Some((s, pages))
}

/// X10: a long report in several languages, both ways round. All that's in it can be read from the file again, and nothing
/// is beyond the edge of a page.
#[test]
fn reports_are_printed_whole() {
    let mut p = example();
    let shop = p.model.objects.values().find(|o| o.name == "Shop").unwrap().clone();
    let words = ["The payment gateway retries twice.", "Zahlungen werden zweimal geprüft, Größe und Übertragung.", "注文は一度だけ処理されます。支払いは後で確認されます。", "Заказ обрабатывается один раз.", "تتم معالجة الطلب مرة واحدة", "Η παραγγελία ελέγχεται."];
    for i in 0..60 {
        let text: Vec<String> = (0..6).map(|n| format!("Note{i}x{n} {}", words[(i + n) % words.len()])).collect();
        let o = Object { id: format!("extra{i}"), name: format!("Extra service {i}"), kind: ObjectKind::App, parent: Some(shop.id.clone()), domain: shop.domain.clone(), description: text.join("\n\n") + " " + &"averyverylongword".repeat(12), ..Default::default() };
        p.model.objects.insert(o.id.clone(), Arc::new(o));
        let c = Connection { id: format!("line{i}"), name: format!("Calls number {i}"), from: format!("extra{i}"), to: format!("extra{}", (i + 1) % 60), ..Default::default() };
        p.model.connections.insert(c.id.clone(), Arc::new(c));
    }
    let r = made(&p, &Scope::Landscape, true);
    for landscape in [false, true] {
        let pdf = report_pdf::pdf(&r, &p.model, &p.files, Paper::A4, landscape);
        let Some((text, pages)) = text_of(&pdf, if landscape { "wide" } else { "upright" }) else { return };
        let size = String::from_utf8_lossy(&pdf).matches("/Type /Page ").count();
        assert_eq!(pages, size);
        assert!(pages > 25, "{pages}");
        for i in 0..60 {
            for n in 0..6 {
                assert!(text.contains(&format!("Note{i}x{n} ")), "Note{i}x{n} with {landscape}");
            }
            assert!(text.contains(&format!("Extra service {i}")) && text.contains(&format!("Calls number {i}")));
        }
        for w in ["Größe und Übertragung", "支払いは後で確認されます", "Заказ обрабатывается", "παραγγελία ελέγχεται"] {
            assert!(text.contains(w), "{w}");
        }
        for i in 1..=pages {
            assert!(text.contains(&format!("{i} / {pages}")), "page {i}");
        }
        // where each word is
        let file = folder("pdf boxes").join("x.pdf");
        std::fs::write(&file, &pdf).unwrap();
        let out = Run::new("pdftotext").args(["-bbox", "-enc", "UTF-8"]).arg(&file).arg("-").output().unwrap();
        let (w, h) = if landscape { (841.9, 595.3) } else { (595.3, 841.9) };
        let boxes = String::from_utf8(out.stdout).unwrap();
        let get = |l: &str, k: &str| l.split(&format!("{k}=\"")).nth(1).unwrap().split('"').next().unwrap().parse::<f64>().unwrap();
        let mut count = 0;
        for l in boxes.lines().filter(|l| l.contains("<word")) {
            count += 1;
            assert!(get(l, "xMin") > 50.0 && get(l, "xMax") < w - 50.0 && get(l, "yMin") > 30.0 && get(l, "yMax") < h - 20.0, "{l}");
        }
        assert!(count > 2000);
    }
}

/// X10: chapters, links and names are in the file as they should be.
#[test]
fn printed_reports_can_be_gone_through() {
    let p = fixed();
    let r = report(&p.model, &Graph::new(&p.model), &Scope::Landscape, true).unwrap();
    let pdf = report_pdf::pdf(&r, &p.model, &p.files, Paper::A4, false);
    let Some((text, _)) = text_of(&pdf, "example") else { return };
    for o in p.model.objects.values().filter(|o| o.kind != ObjectKind::Root) {
        assert!(text.contains(&o.name), "{}", o.name);
    }
    assert!(text.contains("Is it in stock?") && text.contains("4a.1"));
    let raw = String::from_utf8_lossy(&pdf).into_owned();
    assert_eq!(raw.matches("/Title <FEFF").count(), 1 + r.sections.len(), "a chapter for each, and the title");
    assert!(raw.contains("/URI (https://example.com/runbook)") && raw.contains("/Dest ["));
    // every object that's referred to is there
    let count = raw.matches(" 0 obj\n").count();
    for n in raw.split(" 0 R").filter_map(|s| s.rsplit(|c: char| !c.is_ascii_digit()).next()?.parse::<usize>().ok()) {
        assert!(n >= 1 && n <= count, "{n} of {count}");
    }
}

/// X13: every part can be had in every format that can have it, a domain with a line to another one included. What isn't in
/// it is only named, and something without connections is there as well.
#[test]
fn parts_and_formats_go_together() {
    let mut h = start_in(None, None);
    h.state_mut().open_example();
    h.run_steps(3);
    let m = model(&h);
    let shop = object(&h, "Shop");
    let alone = Object { id: "alone".into(), name: "Lonely archive".into(), kind: ObjectKind::System, parent: shop.parent.clone(), domain: shop.domain.clone(), ..Default::default() };
    assert!(h.state_mut().carry_out("Add", vec![Command::Put { record: Record::Object(Arc::new(alone)) }]));
    let flow = m.flows.values().find(|f| f.name == "Pay").unwrap().id.clone();
    let scopes = [Scope::Landscape, Scope::Domain(shop.domain.clone()), Scope::Object(shop.id.clone()), Scope::Diagram(of(&m, "Business").id.clone()), Scope::Flow(flow)];
    let mut had = 0;
    for f in Format::ALL {
        for s in &scopes {
            let done = h.state().given(&Giving::new(s.clone(), *f));
            assert_eq!(done.is_ok(), f.fits(s), "{f:?} {s:?}: {:?}", done.err());
            let Ok(b) = h.state().given(&Giving::new(s.clone(), *f)) else { continue };
            had += 1;
            assert!(b.len() > 40, "{f:?} {s:?}");
            // there's no larger part than what was asked for
            if matches!(f, Format::Model | Format::Objects | Format::Markdown | Format::Html | Format::Llms) {
                let t = String::from_utf8_lossy(&b).into_owned();
                assert_eq!(t.contains("Lonely archive"), matches!(s, Scope::Landscape | Scope::Domain(_)), "{f:?} {s:?}");
                if !matches!(s, Scope::Object(_)) {
                    assert_eq!(t.contains("Support agent"), matches!(s, Scope::Landscape | Scope::Domain(_)), "{f:?} {s:?}");
                }
            }
        }
    }
    assert_eq!(had, 5 * 10 + 1 + 3 * 2 + 2);
    let md = String::from_utf8(h.state().given(&Giving::new(scopes[1].clone(), Format::Markdown)).unwrap()).unwrap();
    let after = md.split("## Not in here").nth(1).unwrap();
    assert!(after.contains("- Bank") && !md.contains("Takes the money"), "it's named, and nothing is said about it");
    let gone = Giving::new(Scope::Diagram("nowhere".into()), Format::Pdf);
    assert!(h.state().given(&gone).is_err());
}

/// X08 to X10: all of it is asked for in one window.
#[test]
fn exports_are_asked_for() {
    let mut h = start_in(None, None);
    h.state_mut().open_example();
    h.set_size(vec2(1400.0, 900.0));
    show(&mut h, "Inside the shop");
    push(&mut h, "Filters");
    push(&mut h, "Hide Personal data");
    push(&mut h, "Close filters");
    h.state_mut().ask_give(None, None);
    h.run_steps(3);
    shot(&mut h, "142-export-a-picture");
    let giving = |h: &H| match &h.state().dialog {
        Some(Dialog::Architecture(ArchitectureDialog::Give(g))) => g.clone(),
        _ => panic!("it's closed"),
    };
    let g = giving(&h);
    assert_eq!((g.format, g.filtered, g.look.editable), (Format::Png, true, false), "what can be read by others is only added if it's asked for");
    let png = h.state().given(&g).unwrap();
    assert_eq!(pixels(&png).width(), 1600);
    if let Some(d) = std::env::var_os("EXCALIPANEL_SHOTS") {
        std::fs::write(std::path::Path::new(&d).join("143-exported-as-filtered.png"), &png).unwrap();
        let f = model(&h).flows.values().find(|f| f.name == "Place an order").unwrap().clone();
        let mut g = Giving::new(Scope::Flow(f.id.clone()), Format::Png);
        g.path = Some(f.steps[3].paths()[1].id.clone());
        std::fs::write(std::path::Path::new(&d).join("144-exported-path.png"), h.state().given(&g).unwrap()).unwrap();
    }
    push(&mut h, "PDF");
    push(&mut h, "On its side");
    h.run_steps(2);
    shot(&mut h, "145-export-a-report");
    let g = giving(&h);
    assert!(g.landscape && h.state().given(&g).unwrap().starts_with(b"%PDF"));
}

/// X12: the exports for drawings are the same as ever for drawings, and work on a diagram too, without what's hidden there.
#[test]
fn exports_of_drawings_still_work() {
    let mut h = start_in(None, None);
    h.state_mut().open_example();
    h.run_steps(3);
    show(&mut h, "Inside the shop");
    let ends = |h: &H| (h.state().export_png().unwrap(), h.state().export_svg().unwrap(), h.state().export_pages(false).unwrap(), h.state().export_pages(true).unwrap());
    let all = ends(&h);
    assert!(all.0.starts_with(b"\x89PNG") && all.1.starts_with("<svg") && all.2.starts_with(b"%PDF") && all.3.starts_with(b"PK"));
    push(&mut h, "Filters");
    push(&mut h, "Hide Personal data");
    h.hover_at((900.0, 700.0).into());
    h.run_steps(3);
    let some = ends(&h);
    assert!(pixels(&some.0).height() < pixels(&all.0).height(), "only one row is left");
    assert!(some.1.len() < all.1.len() / 2 && some.2.len() < all.2.len() && some.3.len() < all.3.len());
    // with the drawing in it
    h.state_mut().open_export();
    h.run_steps(3);
    if let Some(Dialog::Export { settings, .. }) = &mut h.state_mut().dialog {
        settings.drawing = true;
    }
    let inside = embed::drawing(&h.state().export_png().unwrap()).unwrap();
    assert!(inside.contains("Web shop") && !inside.contains("Orders DB") && !inside.contains("Receipts worker"));
    press(&mut h, Key::Escape);
    push(&mut h, "Clear");
    h.hover_at((900.0, 700.0).into());
    h.run_steps(3);
    assert_eq!(ends(&h).1, all.1, "as before");
    // a drawing by itself, with a frame for each page
    h.state_mut().new_tab();
    h.run_steps(2);
    let text = r##"{"type":"excalidraw","elements":[
        {"id":"f","type":"frame","x":0,"y":0,"width":300,"height":200,"name":"One"},{"id":"g","type":"frame","x":400,"y":0,"width":300,"height":200,"name":"Two"},
        {"id":"a","type":"rectangle","x":20,"y":20,"width":100,"height":60,"frameId":"f","seed":1,"strokeColor":"#1e1e1e"},{"id":"b","type":"ellipse","x":420,"y":20,"width":100,"height":60,"frameId":"g","seed":2,"strokeColor":"#1e1e1e"}]}"##;
    let dir = folder("exports");
    std::fs::write(dir.join("a.excalidraw"), text).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().open_path(&ctx, &dir.join("a.excalidraw"));
    h.run_steps(3);
    let (_, svg, pdf, _) = ends(&h);
    assert_eq!(String::from_utf8_lossy(&pdf).matches("/Type /Page ").count(), 2);
    assert!(!String::from_utf8_lossy(&pdf).contains("/Type3") && svg.contains("<path"), "nothing about it is different");
}

/// Tags, teams and states are round, and stay clear of the box's curved corners and of each other, also in a box that's small.
#[test]
fn tags_stay_clear_of_the_corners() {
    let p = example();
    let sizes = [None, Some([170.0, 110.0]), Some([420.0, 260.0])];
    let mut seen = 0;
    for size in sizes {
        for d in p.model.diagrams.clone().values() {
            let mut d = (**d).clone();
            for b in d.placements.values_mut().filter(|b| b.inside.is_none()) {
                [b.width, b.height] = size.unwrap_or([b.width, b.height]);
            }
            let s = picture::picture(&p.model, &d, &p.files, &Shown::default());
            for b in d.placements.keys() {
                let Some(r) = s.elements.iter().find(|e| e.id == *b) else { continue };
                let radius = excalidraw_rs::shape::corner_radius(r.width.min(r.height), r);
                let on_it = |e: &&Arc<excalidraw_rs::model::Element>| e.id.starts_with(&format!("{b}-")) && e.id.ends_with("-back");
                let pills: Vec<_> = s.elements.iter().filter(on_it).map(|e| excalidraw_rs::shape::scene_bounds(e)).collect();
                for (i, t) in pills.iter().enumerate() {
                    seen += 1;
                    let half = (t.y2 - t.y1) / 2.0;
                    // the round ends are what's nearest to a corner
                    for x in [t.x1 + half, t.x2 - half] {
                        let y = t.y1 + half;
                        let (inner_x, inner_y) = (x.clamp(r.x + radius, r.x + r.width - radius), y.clamp(r.y + radius, r.y + r.height - radius));
                        let clear = radius - (x - inner_x).hypot(y - inner_y) - half;
                        assert!(clear >= 5.0, "{b} in {} at {size:?}: {clear} from the border", d.name);
                    }
                    let apart = |o: &excalidraw_rs::geom::Bounds| o.x2 <= t.x1 || t.x2 <= o.x1 || o.y2 <= t.y1 || t.y2 <= o.y1;
                    assert!(pills[i + 1..].iter().all(apart), "{b} in {} at {size:?}: one lies on another", d.name);
                }
            }
        }
    }
    assert!(seen > 20, "{seen}");
}
