use core::fmt::{self, Debug};
use std::io;

use jiff::ZonedDateTime;
use serde_json::{Map, Value};
use tracing::field::{Field, Visit};
use tracing::{Dispatch, Event, Subscriber};
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::{FmtContext, FormatEvent, FormatFields, fmt as subscriber};
use tracing_subscriber::registry::LookupSpan;

const SEVERITY: [(&str, u8); 5] = [
    ("TRACE", 1),
    ("DEBUG", 5),
    ("INFO", 9),
    ("WARN", 13),
    ("ERROR", 17),
];

#[derive(Default)]
struct Fields {
    attributes: Map<String, Value>,
    body: String,
}

impl Visit for Fields {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        let text = format!("{value:?}");
        if field.name() == "message" {
            self.body = text;
        } else {
            drop(self.attributes.insert(field.name().to_owned(), text.into()));
        }
    }
}

struct Otel;

impl<S, N> FormatEvent<S, N> for Otel
where
    S: Subscriber + for<'span> LookupSpan<'span>,
    N: for<'writer> FormatFields<'writer> + 'static,
{
    fn format_event(
        &self,
        _ctx: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        writeln!(writer, "{}", record(event))
    }
}

pub(crate) fn dispatch(level: LevelFilter) -> Dispatch {
    Dispatch::new(
        subscriber()
            .log_internal_errors(false)
            .event_format(Otel)
            .with_max_level(level)
            .with_writer(io::stderr)
            .finish(),
    )
}

fn record(event: &Event<'_>) -> Value {
    let mut fields = Fields::default();
    event.record(&mut fields);
    let meta = event.metadata();
    let level = meta.level().as_str();
    let severity = SEVERITY
        .iter()
        .find(|entry| entry.0 == level)
        .map(|entry| entry.1);
    let now = ZonedDateTime::now();
    let mut scope = Map::new();
    drop(scope.insert("name".to_owned(), meta.target().into()));
    let mut out = Map::new();
    drop(out.insert("attributes".to_owned(), Value::Object(fields.attributes)));
    drop(out.insert("body".to_owned(), fields.body.into()));
    drop(out.insert("scope".to_owned(), Value::Object(scope)));
    drop(out.insert("severityNumber".to_owned(), severity.into()));
    drop(out.insert("severityText".to_owned(), level.into()));
    drop(out.insert("time".to_owned(), now.to_string().into()));
    let nanos = now.timestamp().as_nanosecond().to_string();
    drop(out.insert("timeUnixNano".to_owned(), nanos.into()));
    Value::Object(out)
}
