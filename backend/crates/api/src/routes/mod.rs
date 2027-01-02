//! Endpoints: one folder per feature, one file per endpoint.

mod alerts;
mod auth;
mod billing_profiles;
mod charges;
mod contact_requests;
mod contacts;
mod customer_tickets;
mod dashboard;
mod devices;
mod email_reports;
mod expenses;
mod fields;
mod files;
mod health;
mod history;
mod invoices;
mod isp_payments;
mod isps;
mod link_credentials;
mod link_equipment;
mod links;
mod lists;
mod locations;
mod mail_logs;
mod modules;
mod monitoring;
mod noc_wall;
mod projects;
mod reference;
mod reports;
mod role_sets;
mod roles;
mod saved_replies;
mod search;
mod sellers;
mod site_imports;
mod tax_categories;
mod teams;
mod ticket_emails;
mod ticket_rules;
mod ticket_settings;
mod ticket_targets;
mod ticket_views;
mod tickets;
mod two_factor;
mod users;
mod work_calendars;

use utoipa::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{openapi::ApiInfo, state::AppState};

/// Content type of Excel files.
const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

/// Collects every endpoint under `/api`.
pub fn router() -> OpenApiRouter<AppState> {
    let features = OpenApiRouter::new()
        .routes(routes!(health::health))
        .merge(alerts::router())
        .merge(auth::router())
        .merge(modules::router())
        .merge(role_sets::router())
        .merge(roles::router())
        .merge(customer_tickets::router())
        .merge(dashboard::router())
        .merge(devices::router())
        .merge(billing_profiles::router())
        .merge(charges::router())
        .merge(contact_requests::router())
        .merge(contacts::router())
        .merge(email_reports::router())
        .merge(expenses::router())
        .merge(fields::router())
        .merge(files::router())
        .merge(history::router())
        .merge(invoices::router())
        .merge(isp_payments::router())
        .merge(isps::router())
        .merge(mail_logs::router())
        .merge(link_credentials::router())
        .merge(link_equipment::router())
        .merge(links::router())
        .merge(lists::router())
        .merge(locations::router())
        .merge(monitoring::router())
        .merge(noc_wall::router())
        .merge(projects::router())
        .merge(reference::router())
        .merge(reports::router())
        .merge(saved_replies::router())
        .merge(search::router())
        .merge(sellers::router())
        .merge(site_imports::router())
        .merge(tax_categories::router())
        .merge(teams::router())
        .merge(ticket_emails::router())
        .merge(ticket_rules::router())
        .merge(ticket_settings::router())
        .merge(ticket_targets::router())
        .merge(ticket_views::router())
        .merge(tickets::router())
        .merge(two_factor::router())
        .merge(users::router())
        .merge(work_calendars::router());
    OpenApiRouter::with_openapi(ApiInfo::openapi()).nest("/api", features)
}
