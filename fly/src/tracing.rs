use std::collections::HashMap;

use opentelemetry::trace::TracerProvider as _;
use opentelemetry::{global, KeyValue};

use opentelemetry_otlp::{WithExportConfig, WithHttpConfig};
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::resource::ResourceBuilder;
use opentelemetry_sdk::{trace as sdktrace, Resource};
use opentelemetry_semantic_conventions as semcov;
use shared::env::{load_public, load_secret, EnvError};
use thiserror::Error;
use tracing::{debug, info, span};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::{fmt, EnvFilter, Registry};

#[derive(Debug, Error)]
pub enum TracingError {
    #[error(transparent)]
    Env(#[from] EnvError),
    #[error("failed to build the span exporter")]
    Exporter(#[from] opentelemetry_otlp::ExporterBuildError),
    #[error("failed to set the global tracing subscriber")]
    Subscriber(#[from] tracing::subscriber::SetGlobalDefaultError),
}

pub fn init_opentelemetry_from_environment() -> Result<(), TracingError> {
    let honeycomb_api_key = load_secret("HONEYCOMB_API_KEY")?;
    let tracing_exporter_http_endpoint = load_public("OTEL_EXPORTER_OTLP_TRACES_ENDPOINT")?;
    debug!("using '{}' as endpoint", tracing_exporter_http_endpoint);

    let headers = HashMap::from([("x-honeycomb-team".into(), honeycomb_api_key)]);
    let resource = Resource::builder().with_service_name("fosdem2024");
    let resource =
        add_optional_resource_from_env(resource, "FLY_REGION", semcov::resource::CLOUD_REGION);
    // kept as `deployment.environment` (rather than `deployment.environment.name`) so existing queries still work
    #[allow(deprecated)]
    let resource = add_optional_resource_from_env(
        resource,
        "OTEL_DEPLOYMENT_ENVIRONMENT",
        semcov::attribute::DEPLOYMENT_ENVIRONMENT,
    );
    let resource = add_optional_resource_from_env(
        resource,
        "FLY_MACHINE_VERSION",
        semcov::resource::HOST_IMAGE_ID,
    );

    global::set_text_map_propagator(TraceContextPropagator::new());

    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .with_endpoint(tracing_exporter_http_endpoint)
        .with_headers(headers)
        .build()?;
    let provider = sdktrace::SdkTracerProvider::builder()
        .with_batch_exporter(exporter)
        .with_resource(resource.build())
        .with_sampler(sdktrace::Sampler::AlwaysOn)
        .build();
    let tracer = provider.tracer("fosdem");
    global::set_tracer_provider(provider);

    let telemetry_layer = tracing_opentelemetry::layer().with_tracer(tracer);

    let fmt_layer = fmt::layer().with_target(false);
    let filter_layer = EnvFilter::try_from_default_env()
        .or_else(|_| EnvFilter::try_new("info"))
        .unwrap();

    let subscriber = Registry::default()
        .with(telemetry_layer)
        .with(filter_layer)
        .with(fmt_layer);

    tracing::subscriber::set_global_default(subscriber)?;
    let root = span!(tracing::Level::TRACE, "init_from_environment");
    let _enter = root.enter();
    info!("tracing initialised globally");

    Ok(())
}

fn add_optional_resource_from_env(
    resource: ResourceBuilder,
    env_variable_name: &'static str,
    semantic_name: &'static str,
) -> ResourceBuilder {
    if let Ok(value) = std::env::var(env_variable_name) {
        resource.with_attribute(KeyValue::new(semantic_name, value))
    } else {
        resource
    }
}

pub fn init_safe_default_from_environment() {
    tracing_subscriber::fmt::init();
}
