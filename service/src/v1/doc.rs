//! The description of all operations, as OpenAPI 3.1. It's made from what the operations say of themselves.

use super::call::{At, Paging};
use super::{ALL, Gives, Operation, SchemaOf, VERSION, schema_of};
use crate::keys::{Level, Meter};
use axum::http::Method;
use excalidraw_rs::architecture::Id;
use schemars::generate::SchemaSettings;
use schemars::{JsonSchema, SchemaGenerator};
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;

/// What went wrong.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Fault {
    /// For programs: `sign-in`, `not-found`, `not-allowed`, `bad-request`, `conflict`, `wrong`, `both`, `behind`, `too-many`, `busy` or `broken`.
    pub error: String,
    /// For people. It can change.
    pub message: String,
    /// With `wrong`: what of the model can't be like this.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wrong: Option<Wrong>,
    /// With `both`: what somebody else changed too since the expected revision.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub both: Option<Vec<Value>>,
}

/// What of a model can't be as it was asked for.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct Wrong {
    /// Such as `missing-reference`, `duplicate-name`, `read-only` or `invalid-field`.
    pub code: String,
    pub message: String,
    /// The record that's wrong.
    pub id: Option<Id>,
    pub field: Option<String>,
}

fn fields(g: &mut SchemaGenerator, s: SchemaOf) -> Vec<(String, Value, bool)> {
    let v = s(g).to_value();
    // it's a reference to one that was named
    let v = match v["$ref"].as_str().and_then(|r| r.rsplit('/').next()).and_then(|n| g.definitions().get(n)) {
        Some(d) => d.clone(),
        None => v,
    };
    let needed: Vec<&str> = v["required"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    v["properties"].as_object().into_iter().flatten().map(|(k, x)| (k.clone(), x.clone(), needed.contains(&k.as_str()))).collect()
}

fn generator() -> SchemaGenerator {
    SchemaSettings::draft2020_12().with(|s| s.definitions_path = "/components/schemas".into()).into_generator()
}

impl Operation {
    fn queries(&self, g: &mut SchemaGenerator) -> Vec<(String, Value, bool)> {
        let mut all = self.query.map(|q| fields(g, q)).unwrap_or_default();
        if self.at {
            all.extend(fields(g, schema_of::<At>).into_iter().filter(|f| self.method == Method::GET || f.0 != "version"));
        }
        if self.paged {
            all.extend(fields(g, schema_of::<Paging>));
        }
        all
    }

    pub fn known_queries(&self) -> &[String] {
        self.queries.get_or_init(|| self.queries(&mut generator()).into_iter().map(|q| q.0).collect())
    }

    fn describe(&self, g: &mut SchemaGenerator) -> Value {
        let mut parameters: Vec<Value> = self.path.split('/').filter_map(|p| p.strip_prefix('{')?.strip_suffix('}')).map(|p| {
            json!({ "name": p, "in": "path", "required": true, "schema": { "type": "string" } })
        }).collect();
        for (name, mut schema, required) in self.queries(g) {
            let about = schema.as_object_mut().and_then(|s| s.remove("description"));
            // it's either there or not, and never null
            if let Some(Value::Array(l)) = schema.get_mut("type") {
                l.retain(|t| t != "null");
                if let [one] = &l[..] {
                    schema["type"] = one.clone();
                }
            }
            if let Some(one) = schema["anyOf"].as_array().filter(|l| l.len() == 2 && l[1]["type"] == "null").map(|l| l[0].clone()) {
                schema = one;
            }
            let mut p = json!({ "name": name, "in": "query", "required": required, "schema": schema });
            if let Some(a) = about {
                p["description"] = a;
            }
            parameters.push(p);
        }
        let changes = self.method != Method::GET;
        if changes {
            parameters.push(json!({ "$ref": "#/components/parameters/IdempotencyKey" }));
        }
        let revised = changes && !self.beside && self.path.starts_with("/landscapes/{landscape}");
        if revised {
            parameters.push(json!({ "$ref": "#/components/parameters/ExpectedRevision" }));
        }
        if let Some((name, about)) = self.header {
            parameters.push(json!({ "name": name, "in": "header", "required": true, "schema": { "type": "string" }, "description": about }));
        }
        let schema = |g: &mut SchemaGenerator, s: SchemaOf| s(g).to_value();
        let (status, content) = match &self.gives {
            Gives::Nothing => ("204", None),
            Gives::Json(s) => (self.status(), Some(json!({ "application/json": { "schema": schema(g, *s) } }))),
            Gives::File(l) => ("200", Some(l.iter().map(|m| (m.to_string(), json!({}))).collect::<Map<_, _>>().into())),
        };
        let mut answer = json!({ "description": if status == "204" { "It's done." } else { "Here it is." }, "headers": { "Revision": { "$ref": "#/components/headers/Revision" } } });
        if let Some(c) = content {
            answer["content"] = c;
        }
        let mut answers = Map::from_iter([(status.to_string(), answer)]);
        for f in ["BadRequest", "SignIn", "NotAllowed", "NotFound", "Conflict", "Wrong", "TooMany"] {
            let status = match f {
                "BadRequest" => "400",
                "SignIn" => "401",
                "NotAllowed" => "403",
                "NotFound" => "404",
                "Conflict" if changes => "409",
                "Wrong" if changes => "422",
                "TooMany" => "429",
                _ => continue,
            };
            answers.insert(status.into(), json!({ "$ref": format!("#/components/responses/{f}") }));
        }
        if revised {
            answers.insert("410".into(), json!({ "$ref": "#/components/responses/Behind" }));
        }
        let tag = self.id.split('.').next().unwrap_or_default();
        let mut o = json!({
            "operationId": self.id, "summary": self.title, "tags": [tag], "parameters": parameters, "responses": answers,
            "x-needs": word(self.needs), "x-counts-as": meter(self.meter),
        });
        if self.reports {
            o["x-also-for"] = json!("report");
        }
        if let Some((mime, s)) = &self.body {
            o["requestBody"] = json!({ "required": true, "content": { *mime: { "schema": schema(g, *s) } } });
        }
        o
    }

    fn status(&self) -> &'static str {
        // each says by itself what it answers with, and this is what's usual
        match self.id.rsplit('.').next() {
            Some("create" | "copy" | "duplicate" | "invite") => "201",
            Some("begin") => "202",
            _ => "200",
        }
    }
}

fn word(l: Level) -> &'static str {
    match l {
        Level::Report => "report",
        Level::Read => "read",
        Level::Write => "write",
        Level::Admin => "admin",
    }
}

fn meter(m: Meter) -> &'static str {
    match m {
        Meter::Read => "read",
        Meter::Write => "write",
        Meter::Import => "import",
        Meter::Export => "export",
    }
}

/// Takes out what only somebody who reads the code here can look up.
fn tidied(v: &mut Value) {
    match v {
        Value::Object(m) => {
            if let Some(Value::String(d)) = m.get_mut("description")
                && let Some(i) = d.find(" See `")
            {
                d.truncate(i);
            }
            m.values_mut().for_each(tidied);
        }
        Value::Array(l) => l.iter_mut().for_each(tidied),
        _ => {}
    }
}

fn referred(v: &Value, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(m) => {
            out.extend(m.get("$ref").and_then(Value::as_str).and_then(|r| r.strip_prefix("#/components/schemas/")).map(String::from));
            m.values().for_each(|v| referred(v, out));
        }
        Value::Array(l) => l.iter().for_each(|v| referred(v, out)),
        _ => {}
    }
}

pub fn openapi() -> Value {
    let mut d = described();
    // what only had the fields for queries isn't needed any more
    loop {
        let mut needed = BTreeSet::new();
        referred(&d, &mut needed);
        let Some(all) = d["components"]["schemas"].as_object_mut() else { break };
        let before = all.len();
        all.retain(|k, _| needed.contains(k));
        if all.len() == before {
            break;
        }
    }
    tidied(&mut d);
    d
}

fn described() -> Value {
    let mut g = generator();
    let mut paths: Map<String, Value> = Map::new();
    for o in ALL.iter() {
        let at = paths.entry(o.path).or_insert_with(|| json!({}));
        at[o.method.as_str().to_lowercase()] = o.describe(&mut g);
    }
    let webhooks = super::hooks::described(&mut g);
    let fault = g.subschema_for::<Fault>().to_value();
    let failed = |about: &str| json!({ "description": about, "content": { "application/json": { "schema": fault } } });
    let mut many = failed("Too much was asked for in this minute. `Retry-After` has the seconds to wait.");
    many["headers"] = json!({ "Retry-After": { "schema": { "type": "integer" } } });
    json!({
        "openapi": "3.1.0",
        "info": {
            "title": "Excalipanel",
            "version": VERSION,
            "description": "Shared landscapes of Excalipanel, for other programs. Sign in with a key of an organization: `Authorization: Bearer exk_…`. \
                Fields and operations can be added to version 1, but none are taken away or mean something else.",
            "license": { "name": "MIT", "identifier": "MIT" },
        },
        "servers": [{ "url": "{address}/api/v1", "variables": { "address": { "default": "http://localhost:8080", "description": "Where your server is." } } }],
        "security": [{ "key": [] }],
        "paths": paths,
        "webhooks": webhooks,
        "components": {
            "securitySchemes": { "key": { "type": "http", "scheme": "bearer", "description": "A key that an admin made on the page of the organization." } },
            "parameters": {
                "IdempotencyKey": { "name": "Idempotency-Key", "in": "header", "required": false, "schema": { "type": "string", "maxLength": 200 },
                    "description": "Made up for each request. If the answer gets lost, ask again with the same one within a day: it's done once, and you get the same answer." },
                "ExpectedRevision": { "name": "Expected-Revision", "in": "header", "required": false, "schema": { "type": "integer", "minimum": 0 },
                    "description": "The `Revision` you had seen. If somebody changed the same since, nothing is done and the answer is 409 `both`. What they changed elsewhere stays." },
            },
            "headers": { "Revision": { "description": "The revision of the landscape that the answer is of.", "schema": { "type": "integer" } } },
            "responses": {
                "BadRequest": failed("What was sent makes no sense."), "SignIn": failed("There's no key, or it doesn't work any more."),
                "NotAllowed": failed("The key can't do this."), "NotFound": failed("It isn't there, or it isn't for this key. Which one of the two isn't told."),
                "Conflict": failed("It can't be done as things are: `conflict`, or `both` if somebody else changed the same."),
                "Wrong": failed("The model can't be like this. `wrong` has the record and the field."),
                "Behind": failed("Too much was changed since the expected revision. Load it again."), "TooMany": many,
            },
            "schemas": g.take_definitions(true),
        },
    })
}

