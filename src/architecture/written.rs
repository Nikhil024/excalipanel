//! What's written down next to the objects of a model: contracts of interfaces, channels for events, and documents.
//!
//! All of these are records like any other. They need schema 3 of the project's file.

use super::Id;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

fn unset<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

/// The most that the text of a contract or the schema of a channel can have, in bytes.
pub const MOST_WRITTEN: usize = 1 << 20;
/// The same for a document.
pub const MOST_IN_DOCUMENT: usize = 256 << 10;
/// How large an attached file can be, and all of a landscape together. The file of a project has all of them in it.
pub const MOST_ATTACHED: u64 = 10 << 20;
pub const MOST_ATTACHED_IN_ALL: u64 = 50 << 20;

/// In which language a contract is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum ContractKind {
    /// HTTP, as OpenAPI or Swagger describes it.
    #[default]
    Openapi,
    /// Services and messages of a `.proto` file.
    Grpc,
    Graphql,
    /// Channels and messages.
    Asyncapi,
    /// The tools of an MCP server.
    Mcp,
}

/// What's agreed between those that offer an interface and those that use it.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Contract {
    pub id: Id,
    pub name: String,
    pub kind: ContractKind,
    /// As people call it, such as 2.1. What the text says about itself can be another one.
    #[serde(default, skip_serializing_if = "unset")]
    pub version: String,
    /// Markdown.
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    /// The contract itself, as it was written or last read.
    #[serde(default, skip_serializing_if = "unset")]
    pub text: String,
    /// The file it's read from again when somebody asks for that. Beside the project's file if it isn't a full path.
    #[serde(default, skip_serializing_if = "unset")]
    pub file: String,
    /// When that was read last, in milliseconds since 1970.
    #[serde(default, skip_serializing_if = "unset")]
    pub read: i64,
    /// Where it can be looked at. It's only ever opened by a click.
    #[serde(default, skip_serializing_if = "unset")]
    pub url: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub servers: Vec<Address>,
    /// The objects that offer it.
    #[serde(default, skip_serializing_if = "unset")]
    pub providers: Vec<Id>,
    /// The objects that use it.
    #[serde(default, skip_serializing_if = "unset")]
    pub consumers: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Where something answers.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Address {
    pub url: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// What carries the messages of a channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Broker {
    Kafka,
    Nats,
    Rabbitmq,
    Sqs,
    Redis,
    Pulsar,
    #[default]
    Other,
}

/// In which language the schema of a message is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum MessageFormat {
    #[default]
    JsonSchema,
    Avro,
    Protobuf,
    Text,
}

/// Something that messages go through, with who puts them in and who takes them out.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Channel {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub broker: Broker,
    /// What the broker calls it: a topic, a subject, a queue.
    #[serde(default, skip_serializing_if = "unset")]
    pub topic: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub format: MessageFormat,
    #[serde(default, skip_serializing_if = "unset")]
    pub schema: String,
    /// Markdown.
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    /// The store in the model that stands for it, if there's one.
    #[serde(default, skip_serializing_if = "unset")]
    pub object: Option<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub producers: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub consumers: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A page of its own, about any number of things.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Document {
    pub id: Id,
    pub title: String,
    /// Markdown.
    #[serde(default, skip_serializing_if = "unset")]
    pub text: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub tags: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub objects: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub diagrams: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub decisions: Vec<Id>,
    /// By the id of the file, which is where its contents are.
    #[serde(default, skip_serializing_if = "unset")]
    pub attachments: BTreeMap<Id, Attachment>,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A file that's attached to a document. What's in it is among the files of the project, under the same id.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    pub name: String,
    /// In bytes.
    #[serde(default, skip_serializing_if = "unset")]
    pub size: u64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

macro_rules! words {
    ($kind:ident: $($one:ident $id:literal $name:literal,)*) => {
        impl $kind {
            pub const ALL: &[$kind] = &[$($kind::$one,)*];

            /// As it's in files.
            pub fn id(self) -> &'static str {
                match self { $($kind::$one => $id,)* }
            }

            /// As people call it.
            pub fn name(self) -> &'static str {
                match self { $($kind::$one => $name,)* }
            }
        }
    };
}

words! { ContractKind:
    Openapi "openapi" "OpenAPI",
    Grpc "grpc" "gRPC",
    Graphql "graphql" "GraphQL",
    Asyncapi "asyncapi" "AsyncAPI",
    Mcp "mcp" "MCP tools",
}

words! { Broker:
    Kafka "kafka" "Kafka",
    Nats "nats" "NATS",
    Rabbitmq "rabbitmq" "RabbitMQ",
    Sqs "sqs" "Amazon SQS",
    Redis "redis" "Redis",
    Pulsar "pulsar" "Pulsar",
    Other "other" "Other",
}

words! { MessageFormat:
    JsonSchema "json-schema" "JSON Schema",
    Avro "avro" "Avro",
    Protobuf "protobuf" "Protobuf",
    Text "text" "Text",
}
