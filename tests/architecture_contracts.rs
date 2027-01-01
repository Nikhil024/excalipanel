//! What's read of contracts, what's said about two texts of one, and that nothing that others wrote does harm.

use excalidraw_rs::architecture::contracts::compare::{Comparison, Weight, compare};
use excalidraw_rs::architecture::contracts::{self, Field, MOST_ITEMS, Outline, Way, guess, message, read};
use excalidraw_rs::architecture::{ContractKind, MOST_WRITTEN, MessageFormat};
use std::time::{Duration, Instant};

fn file(name: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/data/architecture/contracts/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn item<'a>(o: &'a Outline, name: &str) -> &'a contracts::Item {
    o.groups.iter().flat_map(|g| &g.items).find(|i| format!("{} {}", i.verb, i.name) == name).unwrap_or_else(|| panic!("no {name} in {:?}", o.groups.iter().flat_map(|g| &g.items).map(|i| format!("{} {}", i.verb, i.name)).collect::<Vec<_>>()))
}

fn field<'a>(l: &'a [Field], name: &str) -> &'a Field {
    l.iter().find(|f| f.name == name).unwrap_or_else(|| panic!("no {name} in {l:?}"))
}

#[test]
fn openapi_is_read_by_tag() {
    let o = read(ContractKind::Openapi, &file("orders-1.yaml")).unwrap();
    assert_eq!((o.title.as_str(), o.version.as_str(), o.language.as_str()), ("Orders API", "1.4.0", "OpenAPI 3.0.3"));
    assert_eq!(o.servers[0], ("https://api.example.com/v1".into(), "Live".into()));
    assert_eq!(o.groups.iter().map(|g| (g.name.as_str(), g.items.len())).collect::<Vec<_>>(), [("Orders", 4), ("", 1)]);
    let list = item(&o, "GET /orders");
    assert_eq!(list.summary, "List orders");
    let limit = field(&list.parts[0].fields, "limit");
    assert_eq!((limit.kind.as_str(), limit.usual.as_str(), limit.limits.as_str(), limit.needed), ("integer", "50", "at least 1, at most 200", false));
    assert_eq!(field(&list.parts[0].fields, "status").values, ["open", "paid", "sent"]);
    let answer = list.parts.iter().find(|p| p.name == "200").unwrap();
    assert_eq!((answer.way, answer.fields[0].kind.as_str(), &answer.fields[0].of[..]), (Way::Out, "list of Order", &["Order".to_string()][..]));
    assert!(item(&o, "DELETE /orders/{id}").old);
    assert!(field(&item(&o, "GET /orders/{id}").parts[0].fields, "id").needed, "it's said of the path");
    // one that's in itself is only named
    let order = &o.types["Order"];
    assert_eq!(field(&order.fields, "parent").of, ["Order"]);
    assert!(field(&order.fields, "parent").inside.is_empty() && field(&order.fields, "note").kind == "string or null");
    assert_eq!(o.types["Status"].values.len(), 3);
    assert!(o.notes.is_empty(), "{:?}", o.notes);
    // the same as JSON
    let n: serde_json::Value = serde_json::from_str(&serde_json::to_string(&serde_json::json!({ "openapi": "3.1.0", "paths": { "/a": { "post": { "requestBody": { "content": { "application/json": { "schema": { "type": ["string", "null"] } } } } } } } })).unwrap()).unwrap();
    let j = read(ContractKind::Openapi, &n.to_string()).unwrap();
    assert_eq!(item(&j, "POST /a").parts[0].fields[0].kind, "string or null");
}

#[test]
fn swagger_and_types_made_of_others_are_read() {
    let o = read(ContractKind::Openapi, r##"{ "swagger": "2.0", "info": { "title": "Old", "version": "1" }, "host": "a.example.com", "basePath": "/x", "schemes": ["https"], "consumes": ["application/json"],
      "paths": { "/pets": { "post": { "parameters": [ { "name": "pet", "in": "body", "required": true, "schema": { "$ref": "#/definitions/Dog" } }, { "name": "dry", "in": "query", "type": "boolean" } ], "responses": { "200": { "description": "ok", "schema": { "$ref": "#/definitions/Pet" } } } } } },
      "definitions": { "Pet": { "type": "object", "required": ["name"], "properties": { "name": { "type": "string" } } }, "Dog": { "allOf": [ { "$ref": "#/definitions/Pet" }, { "type": "object", "properties": { "barks": { "type": "boolean" } } } ] } } }"##).unwrap();
    assert_eq!(o.servers[0].0, "https://a.example.com/x");
    let post = item(&o, "POST /pets");
    assert_eq!(post.parts.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Query", "Body", "200"]);
    assert_eq!(post.parts[1].fields[0].of, ["Dog"]);
    assert_eq!(o.types["Dog"].fields.iter().map(|f| (f.name.as_str(), f.needed)).collect::<Vec<_>>(), [("name", true), ("barks", false)]);
    assert_eq!(o.types["Dog"].of, ["Pet"]);
}

#[test]
fn proto_files_are_read() {
    let o = read(ContractKind::Grpc, &file("stock.proto")).unwrap();
    assert_eq!((o.title.as_str(), o.language.as_str()), ("shop.stock.v1", "Protobuf, proto3"));
    assert_eq!(o.groups[0].about, "Tells how much there is of something, and keeps it for an order.");
    assert_eq!(item(&o, "rpc GetLevel").about, "Reads one article.");
    let watch = item(&o, "rpc Watch");
    assert!(watch.old && watch.parts[1].fields[0].kind == "stream of Level");
    let level = &o.types["Level"];
    assert_eq!(level.about, "How much there is.\nIn all places together.");
    assert_eq!(level.kept_free, ["4", "6 to 9", "place"]);
    assert_eq!(field(&level.fields, "article").about, "As in the catalog");
    assert!(field(&level.fields, "count").old);
    assert_eq!(field(&level.fields, "kind").of, ["Level.Kind"], "the one in there");
    assert_eq!(field(&level.fields, "by_place").kind, "map of string to int32");
    assert_eq!(field(&level.fields, "last").limits, "one of more");
    assert_eq!(field(&level.fields, "parts").of, ["Level.Part"]);
    assert_eq!(field(&o.types["Level.Part"].fields, "of").of, ["Level"]);
    assert!(field(&level.fields, "changed").of.is_empty() && o.notes[0].contains("google/protobuf/timestamp.proto"));
    // the second version, with a group and extensions
    let old = read(ContractKind::Grpc, "syntax = \"proto2\"; message A { required int32 a = 1 [default = -3]; optional group B = 2 { optional string c = 1; } extensions 100 to max; } extend A { optional int32 d = 100; }").unwrap();
    assert!(field(&old.types["A"].fields, "a").needed && field(&old.types["A"].fields, "a").usual == "-3");
    assert_eq!(old.types["A.B"].fields[0].name, "c");
}

#[test]
fn graphql_is_read() {
    let o = read(ContractKind::Graphql, &file("shop.graphql")).unwrap();
    assert_eq!(o.about, "What the pages of the shop read.");
    assert_eq!(o.groups.iter().map(|g| (g.name.as_str(), g.items.len())).collect::<Vec<_>>(), [("Queries", 3), ("Mutations", 1)]);
    let list = item(&o, "query products");
    let first = field(&list.parts[0].fields, "first");
    assert_eq!((first.kind.as_str(), first.usual.as_str(), first.needed), ("Int", "20", false));
    assert_eq!((list.parts[1].fields[0].kind.as_str(), list.parts[1].fields[0].needed), ("list of Product", true));
    let product = &o.types["Product"];
    assert_eq!(product.of, ["Node", "Priced"]);
    assert!(field(&product.fields, "oldPrice").old && field(&product.fields, "oldPrice").about == "Use price");
    assert_eq!(field(&product.fields, "price").inside[0].name, "takes currency");
    assert_eq!(field(&o.types["Cart"].fields, "total").of, ["Money"], "it's added to it");
    assert_eq!(o.types["Found"].of, ["Product", "Cart"]);
    assert!(o.types["Currency"].values[1].old);
    let e = read(ContractKind::Graphql, "type A {\n  b: [C\n}").unwrap_err();
    assert_eq!((e.line, e.why.as_str()), (Some(3), "Expected “]”, but there's “}”"));
}

#[test]
fn asyncapi_of_both_versions_is_read() {
    let o = read(ContractKind::Asyncapi, &file("events-2.yaml")).unwrap();
    let placed = item(&o, "sends orders.placed");
    assert_eq!((placed.parts[0].name.as_str(), placed.parts[0].way), ("OrderPlaced", Way::Out));
    assert_eq!(placed.parts[0].fields.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["payload", "trace (header)"]);
    let cancel = item(&o, "receives orders.{region}.cancel");
    assert_eq!(cancel.parts.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["In the address", "Cancel", "CancelAll"]);
    let o = read(ContractKind::Asyncapi, &file("events-3.yaml")).unwrap();
    let placed = item(&o, "sends orders.placed");
    assert_eq!(placed.parts[0].fields.iter().map(|f| (f.name.as_str(), f.kind.as_str())).collect::<Vec<_>>(), [("id", "string"), ("note", "null or string")], "in Avro");
    assert_eq!(item(&o, "has orders.later").parts.len(), 1);
}

#[test]
fn tools_of_mcp_are_read() {
    let o = read(ContractKind::Mcp, &file("tools.json")).unwrap();
    let find = item(&o, "tool find_orders");
    assert_eq!(find.summary, "Find orders");
    assert!(find.about.ends_with("It says that it only reads."));
    let takes = &find.parts[0].fields;
    assert!(field(takes, "text").needed && field(takes, "limit").usual == "10");
    let within = field(takes, "within");
    assert_eq!(within.inside.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["from", "in"], "written out, as it's only in there");
    assert!(within.inside[1].inside.is_empty(), "and the ring ends");
    assert_eq!(item(&o, "tool cancel_order").parts[1].way, Way::Out);
    // the whole answer of a server, and one that's something else
    assert!(read(ContractKind::Mcp, &format!("{{\"jsonrpc\":\"2.0\",\"result\":{}}}", file("tools.json"))).is_ok());
    assert!(read(ContractKind::Mcp, "{\"tools\": 3}").unwrap_err().why.contains("list with the name `tools`"));
}

#[test]
fn what_a_text_is_can_be_told() {
    for (name, kind) in [("orders-1.yaml", ContractKind::Openapi), ("stock.proto", ContractKind::Grpc), ("shop.graphql", ContractKind::Graphql), ("events-3.yaml", ContractKind::Asyncapi), ("tools.json", ContractKind::Mcp)] {
        assert_eq!(guess(&file(name), ""), Some(kind), "{name}");
        assert_eq!(guess(&file(name), name), Some(kind), "{name}");
    }
    assert_eq!(guess("Dear all,\nthe service will be off.", "a.txt"), None);
    assert_eq!(guess("{\"a\": 1}", "a.json"), None);
}

#[test]
fn messages_have_fields_in_three_languages() {
    let o = message(MessageFormat::JsonSchema, r##"{ "title": "Placed", "type": "object", "required": ["id"], "properties": { "id": { "type": "string" }, "by": { "$ref": "#/$defs/Who" } }, "$defs": { "Who": { "type": "object", "properties": { "name": { "type": "string" } } } } }"##).unwrap();
    assert_eq!(o.groups[0].items[0].parts[0].fields.iter().map(|f| (f.name.as_str(), f.kind.as_str())).collect::<Vec<_>>(), [("id", "string"), ("by", "Who")]);
    assert_eq!(o.types["Who"].fields.len(), 1);
    let o = message(MessageFormat::Avro, r#"{ "type": "record", "name": "Node", "fields": [ { "name": "next", "type": ["null", "Node"], "default": null }, { "name": "at", "type": { "type": "long", "logicalType": "timestamp-millis" } } ] }"#).unwrap();
    assert_eq!(o.types["Node"].fields[1].kind, "long (timestamp-millis)");
    assert!(message(MessageFormat::Protobuf, "message A { string b = 1; }").unwrap().types.contains_key("A"));
    assert!(message(MessageFormat::Text, "hello").is_err());
}

fn says(c: &Comparison) -> Vec<String> {
    c.all.iter().map(|d| format!("{} {}: {}", d.weight.id(), d.at.join(" > "), d.what.plain())).collect()
}

fn compared(kind: ContractKind, a: &str, b: &str) -> Comparison {
    compare(kind, &read(kind, a).unwrap(), &read(kind, b).unwrap())
}

#[test]
fn two_versions_of_openapi_say_what_breaks() {
    let c = compared(ContractKind::Openapi, &file("orders-1.yaml"), &file("orders-2.yaml"));
    let all = says(&c);
    let has = |s: &str| assert!(all.iter().any(|a| a == s), "{s}\nis not in\n{}", all.join("\n"));
    has("breaks DELETE /orders/{id}: It's gone");
    has("breaks GET /orders > Query > shop: It's new, and has to be sent");
    has("breaks GET /orders > Query > status: Values that are gone: sent");
    has("breaks NewOrder > customer: It's new, and has to be sent");
    has("breaks Order > lines: It can be left out now");
    has("breaks Order > total: It was integer and is number");
    has("look Status: Values that are new: returned");
    has("fine Order > currency: It's new");
    assert_eq!(all.len(), 8, "{}", all.join("\n"));
    assert_eq!((c.count(Weight::Breaks), c.texts), (6, 1));
    // the other way round it's as different, and against itself there's nothing
    let back = compared(ContractKind::Openapi, &file("orders-2.yaml"), &file("orders-1.yaml"));
    assert!(says(&back).iter().any(|a| a == "breaks Order > currency: It isn't there any more"), "{:?}", says(&back));
    assert!(says(&back).iter().any(|a| a == "look NewOrder > customer: It isn't taken any more"));
    assert!(compared(ContractKind::Openapi, &file("orders-1.yaml"), &file("orders-1.yaml")).is_empty());
}

#[test]
fn names_that_nobody_sends_break_nothing() {
    let a = file("orders-1.yaml");
    // another name for a type and for what's in the path, and another tag
    let b = a.replace("Line'", "Row'").replace("    Line:", "    Row:").replace("/orders/{id}", "/orders/{order}").replace("name: id, in: path", "name: order, in: path").replace("tags: [Orders]", "tags: [Buying]");
    let c = compared(ContractKind::Openapi, &a, &b);
    assert_eq!(c.count(Weight::Breaks) + c.count(Weight::Look), 0, "{:?}", says(&c));
    // but what's in it still counts
    let c = compared(ContractKind::Openapi, &a, &b.replace("        article: { type: string }\n", "        article: { type: integer }\n"));
    assert!(c.count(Weight::Breaks) >= 1, "{:?}", says(&c));
}

#[test]
fn other_languages_have_rules_of_their_own() {
    let a = file("stock.proto");
    let one = |from: &str, to: &str| { assert!(a.contains(from), "{from}"); says(&compared(ContractKind::Grpc, &a, &a.replace(from, to))) };
    assert_eq!(one("string article = 1; //", "string article = 14; //"), ["breaks Level > article: Its number was 1 and is 14"]);
    assert_eq!(one("string article = 1; //", "string product = 1; //"), ["look Level > article: It's called product now. That changes code and JSON, but not what's sent"]);
    assert_eq!(one("int32 count = 3;", "int64 count = 3;"), ["look Reservation > count: It was int32 and is int64"]);
    assert_eq!(one("int32 count = 3;", "string count = 3;"), ["breaks Reservation > count: It was int32 and is string"]);
    assert_eq!(one("  rpc Reserve(stream Reservation) returns (Reserved) {}\n", ""), ["breaks rpc Reserve: It's gone"]);
    assert_eq!(one("reserved \"place\";", ""), ["look Level: These numbers and names can be used again, which isn't safe: place"]);
    let a = file("shop.graphql");
    let one = |from: &str, to: &str| { assert!(a.contains(from), "{from}"); says(&compared(ContractKind::Graphql, &a, &a.replace(from, to))) };
    assert_eq!(one("  name: String!\n", "  name: String\n"), ["breaks Product > name: It can be left out now"]);
    assert_eq!(one("after: String,", "after: String!,"), ["breaks query products > Takes > after: It always has to be there now"]);
    assert_eq!(one("Node & Priced", "Priced"), ["breaks Product: It isn't Node any more"]);
    assert_eq!(one("inStock: Boolean = true", "inStock: Boolean = false"), ["look ProductFilter > inStock: If it isn't said it was true and is false"]);
    assert_eq!(one("text: String, ", ""), ["breaks ProductFilter > text: It isn't taken any more"]);
    // what an app sends is what others get
    let a = file("events-2.yaml");
    let c = says(&compared(ContractKind::Asyncapi, &a, &a.replace("required: [id, at]", "required: [id]")));
    assert_eq!(c, ["breaks Placed > at: It can be left out now"]);
    let a = file("tools.json");
    let c = says(&compared(ContractKind::Mcp, &a, &a.replace("\"required\": [\"text\"]", "\"required\": [\"text\", \"limit\"]")));
    assert_eq!(c, ["fine tool find_orders > Takes > limit: It always has to be there now"], "as it has a usual value");
}

/// Each of these comes from somebody who means harm, or from a program that went wrong.
#[test]
fn broken_and_enormous_texts_do_no_harm() {
    let deep = |a: &str, b: &str, n: usize| a.repeat(n) + &b.repeat(n);
    // eight types of which each is made of the next one, eight times
    let bomb = |named: bool| {
        let all: Vec<String> = (0..30).map(|i| format!("\"T{i}\": {{ \"type\": \"object\", \"allOf\": [{}] }}", (0..8).map(|_| format!("{{\"$ref\":\"#/{}T{}\"}}", if named { "components/schemas/" } else { "$defs/" }, i + 1)).collect::<Vec<_>>().join(","))).collect();
        all.join(",")
    };
    let laughs = "a0: &a0 [x, x, x, x, x, x, x, x, x, x]\n".to_string() + &(1..12).map(|i| format!("a{i}: &a{i} [{}]\n", vec![format!("*a{}", i - 1); 10].join(", "))).collect::<String>() + "openapi: 3.0.0\n";
    let many = |n: usize| format!("openapi: 3.0.0\npaths:\n{}", (0..n).map(|i| format!("  /p{i}:\n    get: {{ summary: a }}\n")).collect::<String>());
    let texts: Vec<(ContractKind, String)> = vec![
        (ContractKind::Openapi, String::new()),
        (ContractKind::Openapi, "\u{0}\u{1}\u{fffe}".into()),
        (ContractKind::Openapi, "{".repeat(900_000)),
        (ContractKind::Openapi, "[".repeat(900_000)),
        (ContractKind::Openapi, "- ".repeat(400_000)),
        (ContractKind::Openapi, "openapi: 3.0.0\npaths: ".to_string() + &deep("{a: ", "}", 50_000)),
        (ContractKind::Openapi, laughs),
        (ContractKind::Openapi, "openapi: 3.0.0\na: &a { b: *a }".into()),
        (ContractKind::Openapi, "openapi: 9.0.0".into()),
        (ContractKind::Openapi, "openapi: 3.0.0\npaths: { /a: { $ref: '#/paths/~1b' }, /b: { $ref: '#/paths/~1a' } }".into()),
        (ContractKind::Openapi, format!("{{\"openapi\":\"3.0.0\",\"components\":{{\"schemas\":{{{}}}}}}}", bomb(true))),
        (ContractKind::Openapi, "{\"openapi\":\"3.0.0\",\"components\":{\"schemas\":{\"A\":{\"$ref\":\"#/components/schemas/A\"},\"B\":{\"items\":{\"$ref\":\"#/components/schemas/B\"}},\"C\":{\"allOf\":[{\"$ref\":\"#/components/schemas/C\"}]}}}}".into()),
        (ContractKind::Openapi, many(24_000)),
        (ContractKind::Mcp, format!("{{\"tools\":[{{\"name\":\"a\",\"inputSchema\":{{\"allOf\":[{{\"$ref\":\"#/$defs/T0\"}}],\"$defs\":{{{}}}}}}}]}}", bomb(false))),
        (ContractKind::Mcp, format!("{{\"tools\":[{}]}}", vec!["{\"name\":\"a\"}"; 80_000].join(","))),
        (ContractKind::Grpc, deep("message A { ", "}", 60_000)),
        (ContractKind::Grpc, "message A { reserved ".to_string() + &"1, ".repeat(300_000)),
        (ContractKind::Grpc, "message A { a b = 99999999999999999999; }".into()),
        (ContractKind::Grpc, "message A { a b = 1 [".to_string() + &"(".repeat(500_000)),
        (ContractKind::Grpc, "/*".into()),
        (ContractKind::Grpc, "\"".repeat(100_001)),
        (ContractKind::Grpc, "message A {".to_string() + &(0..70_000).map(|i| format!("a b={i};")).collect::<String>() + "}"),
        (ContractKind::Graphql, "type A { b: ".to_string() + &"[".repeat(900_000)),
        (ContractKind::Graphql, "\"\"\"".into()),
        (ContractKind::Graphql, "type A { b(c: D = ".to_string() + &"{".repeat(500_000)),
        (ContractKind::Graphql, "type Q {".to_string() + &(0..70_000).map(|i| format!("a{i}(b:C):D ")).collect::<String>() + "}"),
        (ContractKind::Graphql, "union A = ".to_string() + &"B|".repeat(300_000)),
        (ContractKind::Asyncapi, "asyncapi: 3.0.0\nchannels: 3\noperations: [a]".into()),
        (ContractKind::Asyncapi, "asyncapi: 2.0.0\nchannels: { a: { subscribe: { message: { $ref: '#/channels/a/subscribe/message' } } } }".into()),
        (ContractKind::Openapi, "x".repeat(MOST_WRITTEN + 1)),
    ];
    for (kind, text) in texts {
        for kind in [kind, ContractKind::Openapi, ContractKind::Mcp, ContractKind::Graphql] {
            let began = Instant::now();
            let start: String = text.chars().take(40).collect();
            let r = read(kind, &text);
            if let Ok(o) = &r {
                assert!(o.items() <= MOST_ITEMS, "{start}");
                let c = compare(kind, o, o);
                assert!(c.is_empty(), "{start}: {:?}", says(&c).iter().take(3).collect::<Vec<_>>());
                compare(kind, o, &Outline::default());
                compare(kind, &Outline::default(), o);
            }
            let _ = guess(&text, "");
            if began.elapsed() > Duration::from_millis(600) {
                println!("{kind:?} {start:?} {} kB took {:?}", text.len() >> 10, began.elapsed());
            }
            // the build for tests takes some ten times as long as the one that people get
            assert!(began.elapsed() < Duration::from_secs(20), "{kind:?} {start} took {:?}", began.elapsed());
        }
    }
    let o = read(ContractKind::Openapi, &many(8_000)).unwrap();
    assert!(o.items() == MOST_ITEMS && o.notes.iter().any(|n| n.contains("more in it")));
}

/// Texts that are cut off or mixed up anywhere, which finds what nobody thinks of.
#[test]
fn texts_that_are_damaged_anywhere_are_read_or_refused() {
    let all = [("orders-1.yaml", ContractKind::Openapi), ("stock.proto", ContractKind::Grpc), ("shop.graphql", ContractKind::Graphql), ("events-2.yaml", ContractKind::Asyncapi), ("events-3.yaml", ContractKind::Asyncapi), ("tools.json", ContractKind::Mcp)];
    let mut seed = 7u64;
    let mut next = |n: usize| { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as usize % n.max(1) };
    for (name, kind) in all {
        let c: Vec<char> = file(name).chars().collect();
        let whole = read(kind, &file(name)).unwrap();
        for i in 0..400 {
            let mut x = c.clone();
            match i % 4 {
                0 => x.truncate(next(c.len())),
                1 => { let at = next(c.len()); x.drain(at..(at + next(40)).min(c.len())); }
                2 => { let (a, b) = (next(c.len()), next(c.len())); x.swap(a, b); }
                _ => { let at = next(c.len()); x.insert(at, ['{', '}', '"', '\'', ':', '\n', '*', '&', '\\', 'é', '\u{0}'][next(11)]); }
            }
            let text: String = x.into_iter().collect();
            if let Ok(o) = read(kind, &text) {
                let c = compare(kind, &whole, &o);
                assert!(compare(kind, &o, &o).is_empty() && c.all.is_sorted_by_key(|d| d.weight));
            }
        }
    }
}
