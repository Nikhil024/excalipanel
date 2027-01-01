//! Technologies that come with the app, and the icons of all of them.
//!
//! The icons are the app's own: a badge with a few letters, in the colour of its kind. No logo of anybody is in here,
//! nor in the colours. Users can bring pictures of their own, which are kept in the project.

use super::{Id, Model, Object, ObjectKind, Technology, plain_name};
use crate::model::{FileData, Files};
use crate::raster::Images;
use std::sync::Arc;

/// A technology the app knows of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Known {
    /// What `Technology.icon` says for it. Never changes, as it's in files.
    pub key: &'static str,
    pub name: &'static str,
    pub letters: &'static str,
    pub category: &'static str,
    pub url: &'static str,
    pub about: &'static str,
}

const fn known(key: &'static str, name: &'static str, letters: &'static str, category: &'static str, url: &'static str, about: &'static str) -> Known {
    Known { key, name, letters, category, url, about }
}

/// What they're sorted by, with the colours of their badges.
pub const CATEGORIES: [(&str, &str); 16] = [
    ("Language", "#6741d9"),
    ("Framework", "#5f3dc4"),
    ("Client", "#1864ab"),
    ("Database", "#2b8a3e"),
    ("Messaging", "#a61e4d"),
    ("Protocol", "#495057"),
    ("Operations", "#0b7285"),
    ("Network", "#087f5b"),
    ("Monitoring", "#9c36b5"),
    ("Security", "#c92a2a"),
    ("Service", "#364fc7"),
    ("AWS", "#7a4b1f"),
    ("Azure", "#3b5b78"),
    ("Google Cloud", "#6b4e71"),
    ("Platform", "#343a40"),
    ("Data", "#5c7a0b"),
];

/// The colour of badges for technologies that the app doesn't know.
const OTHER: &str = "#5c636a";

impl Known {
    pub fn color(&self) -> &'static str {
        CATEGORIES.iter().find(|c| c.0 == self.category).map_or(OTHER, |c| c.1)
    }

    /// As a record of a model.
    pub fn record(&self, id: Id) -> Technology {
        let text = String::from;
        Technology { id, name: text(self.name), description: text(self.about), url: text(self.url), icon: text(self.key), ..Default::default() }
    }

    pub fn fits(&self, text: &str) -> bool {
        text.split_whitespace().all(|w| [self.name, self.category, self.about].iter().any(|s| s.to_lowercase().contains(w)))
    }
}

/// What's said to be rare: a technology that's of another level than what it's put on. What the app doesn't know can be anywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Odd {
    /// What code is written in or with, on a system or an actor. It's of the apps in there.
    AppsHaveIt,
    /// What things run on, on a component or code. It's of the app or the node.
    ItRunsThere,
    /// What isn't about how things talk to each other, on a connection.
    NotAWay,
}

/// Whether a technology of the catalog is odd on an object of this kind, or on a connection if there's none.
pub fn odd_on(key: &str, kind: Option<ObjectKind>) -> Option<Odd> {
    let category = find(key)?.category;
    let written = matches!(category, "Language" | "Framework" | "Client");
    let runs = matches!(category, "Operations" | "Network" | "Platform");
    match kind {
        None if written || matches!(category, "Operations" | "Monitoring") => Some(Odd::NotAWay),
        Some(ObjectKind::System | ObjectKind::Actor) if written => Some(Odd::AppsHaveIt),
        Some(ObjectKind::Component | ObjectKind::Code) if runs => Some(Odd::ItRunsThere),
        _ => None,
    }
}

pub fn find(key: &str) -> Option<&'static Known> {
    CATALOG.iter().find(|k| k.key == key)
}

/// Those that fit a search, the ones with it in their name first.
pub fn search(text: &str) -> Vec<&'static Known> {
    let text = plain_name(text);
    let mut all: Vec<_> = CATALOG.iter().filter(|k| k.fits(&text)).collect();
    all.sort_by_cached_key(|k| (!plain_name(k.name).contains(&text), plain_name(k.name)));
    all
}

/// The one of a model that stands for this, by its icon or its name.
pub fn in_model<'a>(m: &'a Model, k: &Known) -> Option<&'a Arc<Technology>> {
    let same = |t: &&Arc<Technology>| !t.custom && t.icon == k.key;
    m.technologies.values().find(same).or_else(|| m.technologies.values().find(|t| plain_name(&t.name) == plain_name(k.name)))
}

// ------------------------------------------------------------------ icons

/// How a technology is shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Icon {
    /// A few letters on a colour.
    Badge(String, &'static str),
    /// An image of the project.
    Picture(Id),
}

/// Nothing if it has an image of its own that isn't there.
pub fn icon(t: &Technology, files: &Files) -> Option<Icon> {
    if t.custom {
        return files.contains_key(&t.icon).then(|| Icon::Picture(t.icon.clone()));
    }
    Some(match find(&t.icon) {
        Some(k) => Icon::Badge(k.letters.into(), k.color()),
        None => Icon::Badge(letters(&t.name), OTHER),
    })
}

/// The first letters of a name, two at most.
fn letters(name: &str) -> String {
    let mut words = name.split(|c: char| !c.is_alphanumeric()).filter_map(|w| w.chars().next());
    match (words.next(), words.next()) {
        (Some(a), Some(b)) => a.to_uppercase().chain(b.to_uppercase()).collect(),
        (Some(_), None) => {
            let mut w = name.chars().filter(|c| c.is_alphanumeric());
            w.next().into_iter().flat_map(char::to_uppercase).chain(w.next()).collect()
        }
        _ => "?".into(),
    }
}

/// The technology whose icon an object has: the one that was chosen, or else its first.
pub fn shown_on<'a>(m: &'a Model, o: &Object) -> Option<&'a Arc<Technology>> {
    let chosen = o.icon.as_ref().filter(|i| o.technologies.contains(i));
    m.technologies.get(chosen.or(o.technologies.first())?)
}

/// The pictures of a model's own technologies.
pub fn pictures(m: &Model) -> impl Iterator<Item = &Id> {
    m.technologies.values().filter(|t| t.custom).map(|t| &t.icon)
}

/// The side of a picture as it's kept.
pub const PICTURE: u32 = 256;
pub const MOST_BYTES: usize = 4 << 20;
const LONGEST_SIDE: u32 = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadPicture {
    /// It has more than 4 MB.
    TooHeavy,
    /// It isn't one of the kinds that can be read, whatever its name says, or it's damaged.
    Unreadable,
    /// It has more than 4096 dots at one side.
    TooLarge,
}

/// Makes a picture ready to be kept in a project: a small square PNG with nothing else in it. What it was made from can be
/// a PNG, JPEG, GIF, WebP, BMP or SVG, which is told by what's in it.
pub fn picture(bytes: &[u8]) -> Result<FileData, BadPicture> {
    if bytes.len() > MOST_BYTES {
        return Err(BadPicture::TooHeavy);
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(1000)]);
    let svg = head.trim_start_matches('\u{feff}').trim_start().starts_with('<') && head.contains("<svg");
    let p = if svg {
        // twice as large as it's kept, so that it has smooth edges
        std::rc::Rc::new(crate::raster::small_svg(bytes, PICTURE * 2).ok_or(BadPicture::Unreadable)?)
    } else {
        let reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().map_err(|_| BadPicture::Unreadable)?;
        let (w, h) = reader.into_dimensions().map_err(|_| BadPicture::Unreadable)?;
        if w.max(h) > LONGEST_SIDE {
            return Err(BadPicture::TooLarge);
        }
        let raw = FileData::from_bytes("image/png", bytes);
        let files = Files::from([(raw.id.clone(), Arc::new(raw.clone()))]);
        Images::default().get(&raw.id, &files).ok_or(BadPicture::Unreadable)?
    };
    let k = (PICTURE as f32 / p.width().max(p.height()) as f32).min(1.0);
    let side = |n: u32| ((n as f32 * k).round() as u32).max(1);
    let dots: Vec<u8> = p.pixels().iter().flat_map(|c| { let c = c.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }).collect();
    let all = image::RgbaImage::from_raw(p.width(), p.height(), dots).ok_or(BadPicture::Unreadable)?;
    let small = image::imageops::resize(&all, side(p.width()), side(p.height()), image::imageops::FilterType::Triangle);
    let n = small.width().max(small.height());
    let mut square = image::RgbaImage::new(n, n);
    image::imageops::overlay(&mut square, &small, ((n - small.width()) / 2) as i64, ((n - small.height()) / 2) as i64);
    let mut png = std::io::Cursor::new(vec![]);
    square.write_to(&mut png, image::ImageFormat::Png).map_err(|_| BadPicture::Unreadable)?;
    Ok(FileData::from_bytes("image/png", &png.into_inner()))
}

/// In the order they're listed when nothing is searched for.
pub static CATALOG: [Known; 193] = [
    known("rust", "Rust", "Rs", "Language", "https://www.rust-lang.org", "A compiled language with memory safety and no garbage collector"),
    known("go", "Go", "Go", "Language", "https://go.dev", "A compiled language made for servers and tools"),
    known("python", "Python", "Py", "Language", "https://www.python.org", "A general language, much used for data and scripts"),
    known("java", "Java", "Jv", "Language", "https://dev.java", "A language that runs on the Java virtual machine"),
    known("kotlin", "Kotlin", "Kt", "Language", "https://kotlinlang.org", "A concise language for the Java virtual machine and Android"),
    known("scala", "Scala", "Sc", "Language", "https://www.scala-lang.org", "A functional and object-oriented language for the Java virtual machine"),
    known("csharp", "C#", "C#", "Language", "https://learn.microsoft.com/dotnet/csharp/", "The main language of .NET"),
    known("cpp", "C++", "C++", "Language", "https://isocpp.org", "A compiled language for systems and performance"),
    known("c", "C", "C", "Language", "https://www.open-std.org/jtc1/sc22/wg14/", "The compiled language that most systems are built on"),
    known("javascript", "JavaScript", "JS", "Language", "https://developer.mozilla.org/docs/Web/JavaScript", "The language of web pages"),
    known("typescript", "TypeScript", "TS", "Language", "https://www.typescriptlang.org", "JavaScript with types"),
    known("php", "PHP", "Php", "Language", "https://www.php.net", "A scripting language for web servers"),
    known("ruby", "Ruby", "Rb", "Language", "https://www.ruby-lang.org", "A dynamic language that reads easily"),
    known("swift", "Swift", "Sw", "Language", "https://www.swift.org", "A compiled language for Apple platforms and servers"),
    known("elixir", "Elixir", "Ex", "Language", "https://elixir-lang.org", "A functional language for fault-tolerant systems"),
    known("dart", "Dart", "Da", "Language", "https://dart.dev", "A language for apps on many platforms"),
    known("nodejs", "Node.js", "No", "Framework", "https://nodejs.org", "Runs JavaScript outside of browsers"),
    known("dotnet", ".NET", ".N", "Framework", "https://dotnet.microsoft.com", "A platform for apps in C#, F# and others"),
    known("aspnet", "ASP.NET Core", "AN", "Framework", "https://dotnet.microsoft.com/apps/aspnet", "Web apps and services with .NET"),
    known("spring", "Spring Boot", "SB", "Framework", "https://spring.io/projects/spring-boot", "Java services with little setup"),
    known("quarkus", "Quarkus", "Qk", "Framework", "https://quarkus.io", "Java services made for containers"),
    known("django", "Django", "Dj", "Framework", "https://www.djangoproject.com", "A complete web framework for Python"),
    known("flask", "Flask", "Fl", "Framework", "https://flask.palletsprojects.com", "A small web framework for Python"),
    known("fastapi", "FastAPI", "FA", "Framework", "https://fastapi.tiangolo.com", "Web services in Python with typed interfaces"),
    known("rails", "Ruby on Rails", "RR", "Framework", "https://rubyonrails.org", "A complete web framework for Ruby"),
    known("laravel", "Laravel", "Lv", "Framework", "https://laravel.com", "A complete web framework for PHP"),
    known("express", "Express", "Xp", "Framework", "https://expressjs.com", "A small web framework for Node.js"),
    known("nestjs", "NestJS", "Ns", "Framework", "https://nestjs.com", "Structured services for Node.js"),
    known("phoenix", "Phoenix", "Px", "Framework", "https://www.phoenixframework.org", "A web framework for Elixir"),
    known("react", "React", "Re", "Client", "https://react.dev", "Interfaces of web pages from components"),
    known("angular", "Angular", "Ng", "Client", "https://angular.dev", "A complete framework for web clients"),
    known("vue", "Vue.js", "Vu", "Client", "https://vuejs.org", "A framework for web clients that can be added bit by bit"),
    known("svelte", "Svelte", "Sv", "Client", "https://svelte.dev", "Web interfaces that are compiled ahead"),
    known("nextjs", "Next.js", "Nx", "Client", "https://nextjs.org", "React with pages made on the server"),
    known("flutter", "Flutter", "Ft", "Client", "https://flutter.dev", "Apps for phones, desktops and the web from one source"),
    known("react-native", "React Native", "RN", "Client", "https://reactnative.dev", "Apps for phones with React"),
    known("electron", "Electron", "El", "Client", "https://www.electronjs.org", "Desktop apps with web technology"),
    known("ios", "iOS app", "iOS", "Client", "https://developer.apple.com/ios/", "An app for iPhones"),
    known("android", "Android app", "An", "Client", "https://developer.android.com", "An app for Android phones"),
    known("browser", "Web browser", "Web", "Client", "https://developer.mozilla.org/docs/Web", "A page that runs in any browser"),
    known("postgresql", "PostgreSQL", "Pg", "Database", "https://www.postgresql.org", "An open relational database"),
    known("mysql", "MySQL", "My", "Database", "https://www.mysql.com", "A widely used relational database"),
    known("mariadb", "MariaDB", "Ma", "Database", "https://mariadb.org", "A relational database that goes back to MySQL"),
    known("sqlserver", "SQL Server", "MS", "Database", "https://www.microsoft.com/sql-server", "The relational database of Microsoft"),
    known("oracle", "Oracle Database", "Or", "Database", "https://www.oracle.com/database/", "The relational database of Oracle"),
    known("sqlite", "SQLite", "SL", "Database", "https://www.sqlite.org", "A relational database in a single file"),
    known("mongodb", "MongoDB", "Mo", "Database", "https://www.mongodb.com", "A database of documents"),
    known("cassandra", "Apache Cassandra", "Ca", "Database", "https://cassandra.apache.org", "A database of wide rows over many machines"),
    known("couchbase", "Couchbase", "Cb", "Database", "https://www.couchbase.com", "A distributed database of documents"),
    known("cockroachdb", "CockroachDB", "CR", "Database", "https://www.cockroachlabs.com", "A relational database over many machines"),
    known("neo4j", "Neo4j", "N4", "Database", "https://neo4j.com", "A database of graphs"),
    known("redis", "Redis", "Rd", "Database", "https://redis.io", "Data in memory, for caches and queues"),
    known("memcached", "Memcached", "Mc", "Database", "https://memcached.org", "A simple cache in memory"),
    known("elasticsearch", "Elasticsearch", "ES", "Database", "https://www.elastic.co/elasticsearch", "Search in texts and logs"),
    known("opensearch", "OpenSearch", "OS", "Database", "https://opensearch.org", "Open search in texts and logs"),
    known("clickhouse", "ClickHouse", "CH", "Database", "https://clickhouse.com", "A column database for analysis"),
    known("snowflake", "Snowflake", "Sn", "Database", "https://www.snowflake.com", "A data warehouse as a service"),
    known("databricks", "Databricks", "Db", "Database", "https://www.databricks.com", "Data engineering and analysis as a service"),
    known("influxdb", "InfluxDB", "In", "Database", "https://www.influxdata.com", "A database of time series"),
    known("kafka", "Apache Kafka", "Kf", "Messaging", "https://kafka.apache.org", "A log of events that many can read"),
    known("rabbitmq", "RabbitMQ", "RQ", "Messaging", "https://www.rabbitmq.com", "A broker for messages with queues and routing"),
    known("nats", "NATS", "Na", "Messaging", "https://nats.io", "Light messaging between services"),
    known("activemq", "Apache ActiveMQ", "AQ", "Messaging", "https://activemq.apache.org", "A broker for messages, much used with Java"),
    known("pulsar", "Apache Pulsar", "Pu", "Messaging", "https://pulsar.apache.org", "Messaging and streams over many machines"),
    known("mqtt", "MQTT", "MQ", "Messaging", "https://mqtt.org", "A light protocol for messages of devices"),
    known("http", "HTTP", "Ht", "Protocol", "https://developer.mozilla.org/docs/Web/HTTP", "Requests and answers of the web"),
    known("rest", "REST", "RS", "Protocol", "https://developer.mozilla.org/docs/Glossary/REST", "Resources over HTTP"),
    known("graphql", "GraphQL", "GQ", "Protocol", "https://graphql.org", "Clients ask for exactly the data they need"),
    known("grpc", "gRPC", "gR", "Protocol", "https://grpc.io", "Typed calls between services"),
    known("websocket", "WebSocket", "WS", "Protocol", "https://developer.mozilla.org/docs/Web/API/WebSockets_API", "Both ways between a page and a server"),
    known("soap", "SOAP", "So", "Protocol", "https://www.w3.org/TR/soap/", "Messages in XML"),
    known("sftp", "SFTP", "SF", "Protocol", "https://www.openssh.com", "Files over a secured line"),
    known("smtp", "SMTP", "SM", "Protocol", "https://www.rfc-editor.org/rfc/rfc5321", "How mail is sent"),
    known("oauth", "OAuth 2.0", "OA", "Protocol", "https://oauth.net/2/", "Access on behalf of somebody"),
    known("openid", "OpenID Connect", "OI", "Protocol", "https://openid.net", "Who somebody is, on top of OAuth"),
    known("docker", "Docker", "Dk", "Operations", "https://www.docker.com", "Builds and runs containers"),
    known("kubernetes", "Kubernetes", "K8s", "Operations", "https://kubernetes.io", "Runs containers over many machines"),
    known("k8s-deployment", "Kubernetes Deployment", "KD", "Operations", "https://kubernetes.io/docs/concepts/workloads/controllers/deployment/", "Keeps a number of the same pods running"),
    known("k8s-pod", "Kubernetes Pod", "KP", "Operations", "https://kubernetes.io/docs/concepts/workloads/pods/", "Containers that run together"),
    known("k8s-service", "Kubernetes Service", "KS", "Operations", "https://kubernetes.io/docs/concepts/services-networking/service/", "A steady address for pods"),
    known("k8s-ingress", "Kubernetes Ingress", "KI", "Operations", "https://kubernetes.io/docs/concepts/services-networking/ingress/", "The way into a cluster from outside"),
    known("k8s-job", "Kubernetes Job", "KJ", "Operations", "https://kubernetes.io/docs/concepts/workloads/controllers/job/", "Work that ends once it's done"),
    known("helm", "Helm", "He", "Operations", "https://helm.sh", "Packages for Kubernetes"),
    known("istio", "Istio", "Is", "Operations", "https://istio.io", "A mesh between services"),
    known("openshift", "OpenShift", "Oh", "Operations", "https://www.redhat.com/technologies/cloud-computing/openshift", "Kubernetes with more around it"),
    known("nomad", "Nomad", "Nm", "Operations", "https://www.nomadproject.io", "Runs work over many machines"),
    known("terraform", "Terraform", "Tf", "Operations", "https://www.terraform.io", "Infrastructure written down as code"),
    known("ansible", "Ansible", "As", "Operations", "https://www.redhat.com/ansible", "Sets up machines from written steps"),
    known("jenkins", "Jenkins", "Jk", "Operations", "https://www.jenkins.io", "Builds and delivers software"),
    known("github-actions", "GitHub Actions", "GA", "Operations", "https://github.com/features/actions", "Builds and delivers what's on GitHub"),
    known("gitlab", "GitLab", "GL", "Operations", "https://about.gitlab.com", "Repositories with builds and delivery"),
    known("argocd", "Argo CD", "AC", "Operations", "https://argoproj.github.io/cd/", "Keeps clusters as a repository says"),
    known("nginx", "NGINX", "Nx", "Network", "https://nginx.org", "A web server and proxy"),
    known("apache", "Apache HTTP Server", "Ap", "Network", "https://httpd.apache.org", "A web server"),
    known("haproxy", "HAProxy", "HA", "Network", "https://www.haproxy.org", "Spreads requests over servers"),
    known("envoy", "Envoy", "En", "Network", "https://www.envoyproxy.io", "A proxy between services"),
    known("traefik", "Traefik", "Tr", "Network", "https://traefik.io", "A proxy that finds services by itself"),
    known("kong", "Kong", "Kg", "Network", "https://konghq.com", "A gateway for interfaces"),
    known("cloudflare", "Cloudflare", "Cf", "Network", "https://www.cloudflare.com", "Delivery and protection of websites"),
    known("fastly", "Fastly", "Fa", "Network", "https://www.fastly.com", "Delivery of content near its users"),
    known("prometheus", "Prometheus", "Pr", "Monitoring", "https://prometheus.io", "Collects numbers of running systems"),
    known("grafana", "Grafana", "Gf", "Monitoring", "https://grafana.com", "Charts of running systems"),
    known("datadog", "Datadog", "Dd", "Monitoring", "https://www.datadoghq.com", "Monitoring as a service"),
    known("splunk", "Splunk", "Sp", "Monitoring", "https://www.splunk.com", "Search in logs and events"),
    known("sentry", "Sentry", "Se", "Monitoring", "https://sentry.io", "Collects errors of apps"),
    known("opentelemetry", "OpenTelemetry", "OT", "Monitoring", "https://opentelemetry.io", "A standard for traces, numbers and logs"),
    known("newrelic", "New Relic", "NR", "Monitoring", "https://newrelic.com", "Monitoring as a service"),
    known("keycloak", "Keycloak", "Kc", "Security", "https://www.keycloak.org", "Accounts and signing in"),
    known("auth0", "Auth0", "A0", "Security", "https://auth0.com", "Signing in as a service"),
    known("okta", "Okta", "Ok", "Security", "https://www.okta.com", "Accounts and signing in as a service"),
    known("vault", "HashiCorp Vault", "Va", "Security", "https://www.hashicorp.com/products/vault", "Keeps secrets"),
    known("stripe", "Stripe", "St", "Service", "https://stripe.com", "Payments"),
    known("paypal", "PayPal", "Pp", "Service", "https://www.paypal.com", "Payments"),
    known("twilio", "Twilio", "Tw", "Service", "https://www.twilio.com", "Messages and calls"),
    known("sendgrid", "SendGrid", "SG", "Service", "https://sendgrid.com", "Sends mail"),
    known("salesforce", "Salesforce", "Sf", "Service", "https://www.salesforce.com", "Customers and sales"),
    known("slack", "Slack", "Sl", "Service", "https://slack.com", "Messages of teams"),
    known("shopify", "Shopify", "Sh", "Service", "https://www.shopify.com", "Online shops"),
    known("sap", "SAP", "SAP", "Service", "https://www.sap.com", "Software to run a business with"),
    known("servicenow", "ServiceNow", "SN", "Service", "https://www.servicenow.com", "Requests and incidents"),
    known("aws", "Amazon Web Services", "AWS", "AWS", "https://aws.amazon.com", "The cloud of Amazon"),
    known("aws-lambda", "AWS Lambda", "La", "AWS", "https://aws.amazon.com/lambda/", "Runs functions without servers"),
    known("aws-ec2", "Amazon EC2", "EC2", "AWS", "https://aws.amazon.com/ec2/", "Virtual machines"),
    known("aws-ecs", "Amazon ECS", "ECS", "AWS", "https://aws.amazon.com/ecs/", "Runs containers"),
    known("aws-eks", "Amazon EKS", "EKS", "AWS", "https://aws.amazon.com/eks/", "Kubernetes as a service"),
    known("aws-fargate", "AWS Fargate", "Fg", "AWS", "https://aws.amazon.com/fargate/", "Runs containers without servers"),
    known("aws-s3", "Amazon S3", "S3", "AWS", "https://aws.amazon.com/s3/", "Keeps files of any size"),
    known("aws-rds", "Amazon RDS", "RDS", "AWS", "https://aws.amazon.com/rds/", "Relational databases as a service"),
    known("aws-aurora", "Amazon Aurora", "Au", "AWS", "https://aws.amazon.com/rds/aurora/", "A relational database made for the cloud"),
    known("aws-dynamodb", "Amazon DynamoDB", "DDB", "AWS", "https://aws.amazon.com/dynamodb/", "A database of keys and values"),
    known("aws-elasticache", "Amazon ElastiCache", "EC", "AWS", "https://aws.amazon.com/elasticache/", "Caches as a service"),
    known("aws-redshift", "Amazon Redshift", "RSh", "AWS", "https://aws.amazon.com/redshift/", "A data warehouse"),
    known("aws-sqs", "Amazon SQS", "SQS", "AWS", "https://aws.amazon.com/sqs/", "Queues of messages"),
    known("aws-sns", "Amazon SNS", "SNS", "AWS", "https://aws.amazon.com/sns/", "Sends messages to many"),
    known("aws-eventbridge", "Amazon EventBridge", "EB", "AWS", "https://aws.amazon.com/eventbridge/", "Passes events on by rules"),
    known("aws-kinesis", "Amazon Kinesis", "Kin", "AWS", "https://aws.amazon.com/kinesis/", "Streams of data"),
    known("aws-msk", "Amazon MSK", "MSK", "AWS", "https://aws.amazon.com/msk/", "Kafka as a service"),
    known("aws-stepfunctions", "AWS Step Functions", "SFn", "AWS", "https://aws.amazon.com/step-functions/", "Steps that follow each other"),
    known("aws-apigateway", "Amazon API Gateway", "AG", "AWS", "https://aws.amazon.com/api-gateway/", "The way in for interfaces"),
    known("aws-cloudfront", "Amazon CloudFront", "CF", "AWS", "https://aws.amazon.com/cloudfront/", "Delivers content near its users"),
    known("aws-route53", "Amazon Route 53", "R53", "AWS", "https://aws.amazon.com/route53/", "Names of domains"),
    known("aws-elb", "Elastic Load Balancing", "ELB", "AWS", "https://aws.amazon.com/elasticloadbalancing/", "Spreads requests over targets"),
    known("aws-vpc", "Amazon VPC", "VPC", "AWS", "https://aws.amazon.com/vpc/", "A network of one's own"),
    known("aws-iam", "AWS IAM", "IAM", "AWS", "https://aws.amazon.com/iam/", "Who may do what"),
    known("aws-cognito", "Amazon Cognito", "Co", "AWS", "https://aws.amazon.com/cognito/", "Accounts of an app's users"),
    known("aws-secretsmanager", "AWS Secrets Manager", "SM", "AWS", "https://aws.amazon.com/secrets-manager/", "Keeps secrets"),
    known("aws-cloudwatch", "Amazon CloudWatch", "CW", "AWS", "https://aws.amazon.com/cloudwatch/", "Logs and numbers of what runs"),
    known("azure", "Microsoft Azure", "Az", "Azure", "https://azure.microsoft.com", "The cloud of Microsoft"),
    known("azure-functions", "Azure Functions", "Fn", "Azure", "https://azure.microsoft.com/products/functions", "Runs functions without servers"),
    known("azure-appservice", "Azure App Service", "AS", "Azure", "https://azure.microsoft.com/products/app-service", "Runs web apps"),
    known("azure-vm", "Azure Virtual Machines", "VM", "Azure", "https://azure.microsoft.com/products/virtual-machines", "Virtual machines"),
    known("azure-aks", "Azure Kubernetes Service", "AKS", "Azure", "https://azure.microsoft.com/products/kubernetes-service", "Kubernetes as a service"),
    known("azure-containerapps", "Azure Container Apps", "CA", "Azure", "https://azure.microsoft.com/products/container-apps", "Runs containers without servers"),
    known("azure-blob", "Azure Blob Storage", "Bl", "Azure", "https://azure.microsoft.com/products/storage/blobs", "Keeps files of any size"),
    known("azure-sql", "Azure SQL Database", "SQL", "Azure", "https://azure.microsoft.com/products/azure-sql/database", "SQL Server as a service"),
    known("azure-cosmosdb", "Azure Cosmos DB", "CDB", "Azure", "https://azure.microsoft.com/products/cosmos-db", "A database over many regions"),
    known("azure-servicebus", "Azure Service Bus", "Bus", "Azure", "https://azure.microsoft.com/products/service-bus", "Queues and topics"),
    known("azure-eventhubs", "Azure Event Hubs", "EH", "Azure", "https://azure.microsoft.com/products/event-hubs", "Streams of events"),
    known("azure-eventgrid", "Azure Event Grid", "EG", "Azure", "https://azure.microsoft.com/products/event-grid", "Passes events on"),
    known("azure-logicapps", "Azure Logic Apps", "LA", "Azure", "https://azure.microsoft.com/products/logic-apps", "Steps that follow each other"),
    known("azure-apim", "Azure API Management", "API", "Azure", "https://azure.microsoft.com/products/api-management", "The way in for interfaces"),
    known("azure-frontdoor", "Azure Front Door", "FD", "Azure", "https://azure.microsoft.com/products/frontdoor", "Delivers content near its users"),
    known("azure-entra", "Microsoft Entra ID", "ID", "Azure", "https://www.microsoft.com/security/business/identity-access/microsoft-entra-id", "Accounts and signing in"),
    known("azure-keyvault", "Azure Key Vault", "KV", "Azure", "https://azure.microsoft.com/products/key-vault", "Keeps secrets"),
    known("azure-monitor", "Azure Monitor", "Mon", "Azure", "https://azure.microsoft.com/products/monitor", "Logs and numbers of what runs"),
    known("gcp", "Google Cloud", "GCP", "Google Cloud", "https://cloud.google.com", "The cloud of Google"),
    known("gcp-functions", "Cloud Run functions", "Fx", "Google Cloud", "https://cloud.google.com/functions", "Runs functions without servers"),
    known("gcp-run", "Cloud Run", "Run", "Google Cloud", "https://cloud.google.com/run", "Runs containers without servers"),
    known("gcp-compute", "Compute Engine", "CE", "Google Cloud", "https://cloud.google.com/compute", "Virtual machines"),
    known("gcp-gke", "Google Kubernetes Engine", "GKE", "Google Cloud", "https://cloud.google.com/kubernetes-engine", "Kubernetes as a service"),
    known("gcp-appengine", "App Engine", "AE", "Google Cloud", "https://cloud.google.com/appengine", "Runs web apps"),
    known("gcp-storage", "Cloud Storage", "GCS", "Google Cloud", "https://cloud.google.com/storage", "Keeps files of any size"),
    known("gcp-sql", "Cloud SQL", "CSQ", "Google Cloud", "https://cloud.google.com/sql", "Relational databases as a service"),
    known("gcp-spanner", "Spanner", "Spa", "Google Cloud", "https://cloud.google.com/spanner", "A relational database over many regions"),
    known("gcp-firestore", "Firestore", "FS", "Google Cloud", "https://cloud.google.com/firestore", "A database of documents"),
    known("gcp-bigtable", "Bigtable", "BT", "Google Cloud", "https://cloud.google.com/bigtable", "A database of wide rows"),
    known("gcp-bigquery", "BigQuery", "BQ", "Google Cloud", "https://cloud.google.com/bigquery", "A data warehouse"),
    known("gcp-pubsub", "Pub/Sub", "P/S", "Google Cloud", "https://cloud.google.com/pubsub", "Sends messages to many"),
    known("gcp-dataflow", "Dataflow", "DF", "Google Cloud", "https://cloud.google.com/dataflow", "Works on streams of data"),
    known("gcp-loadbalancing", "Cloud Load Balancing", "LB", "Google Cloud", "https://cloud.google.com/load-balancing", "Spreads requests over targets"),
    known("gcp-iam", "Google Cloud IAM", "IAM", "Google Cloud", "https://cloud.google.com/iam", "Who may do what"),
    known("firebase", "Firebase", "Fb", "Google Cloud", "https://firebase.google.com", "What apps for phones need behind them"),
    known("linux", "Linux", "Lx", "Platform", "https://www.kernel.org", "An open operating system"),
    known("windows-server", "Windows Server", "Win", "Platform", "https://www.microsoft.com/windows-server", "The server system of Microsoft"),
    known("vmware", "VMware", "VMw", "Platform", "https://www.vmware.com", "Virtual machines on own hardware"),
    known("wasm", "WebAssembly", "Wa", "Platform", "https://webassembly.org", "Compiled code in browsers and elsewhere"),
    known("airflow", "Apache Airflow", "Af", "Data", "https://airflow.apache.org", "Runs jobs in the right order"),
    known("spark", "Apache Spark", "Sk", "Data", "https://spark.apache.org", "Works on large data over many machines"),
    known("flink", "Apache Flink", "Fk", "Data", "https://flink.apache.org", "Works on streams of data"),
    known("hadoop", "Apache Hadoop", "Hd", "Data", "https://hadoop.apache.org", "Keeps and works on large data"),
    known("dbt", "dbt", "dbt", "Data", "https://www.getdbt.com", "Changes data in a warehouse"),
    known("tableau", "Tableau", "Tb", "Data", "https://www.tableau.com", "Charts and reports"),
    known("powerbi", "Power BI", "BI", "Data", "https://www.microsoft.com/power-platform/products/power-bi", "Charts and reports"),
];
