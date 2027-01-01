//! Dates in the records that somebody may have to be told about.

use chrono::NaiveDate;
use domain::alerts::{AlertEvent, AlertFact, AlertTarget, AlertWords};
use sqlx::PgConnection;
use uuid::Uuid;

/// A date with everything a message says about it.
struct FactRow {
    key: String,
    project_id: Uuid,
    location_id: Option<Uuid>,
    link_id: Option<Uuid>,
    invoice_id: Option<Uuid>,
    time_zone: String,
    today: NaiveDate,
    date: NaiveDate,
    project: String,
    location: Option<String>,
    link: Option<String>,
    isp: Option<String>,
    what: String,
}

impl FactRow {
    /// Turns the row into a fact. `amount` is money, already written out.
    fn into_fact(self, event: AlertEvent, amount: String) -> AlertFact {
        AlertFact {
            event,
            key: self.key,
            target: AlertTarget {
                project_id: Some(self.project_id),
                location_id: self.location_id,
                link_id: self.link_id,
            },
            invoice_id: self.invoice_id,
            time_zone: self.time_zone,
            today: self.today,
            date: self.date,
            words: AlertWords {
                project: self.project,
                location: self.location.unwrap_or_default(),
                link: self.link.unwrap_or_default(),
                isp: self.isp.unwrap_or_default(),
                what: self.what,
                amount,
                ..AlertWords::default()
            },
        }
    }
}

/// Lists links whose promised date has passed and that never went live. A link
/// that is being changed after it was live keeps its old date, which says nothing.
pub async fn late_installations(conn: &mut PgConnection) -> sqlx::Result<Vec<AlertFact>> {
    let rows = sqlx::query_as!(
        FactRow,
        r#"SELECT concat_ws(':', 'installation', facts.link_id, date) AS "key!",
                  project_id, location_id AS "location_id?", link_id AS "link_id?",
                  NULL::uuid AS invoice_id, time_zone, today AS "today!", date AS "date!",
                  project, location AS "location?", link AS "link?", isp AS "isp?",
                  '' AS "what!"
           FROM (
               SELECT locations.project_id, locations.id AS location_id, links.id AS link_id,
                      countries.time_zone,
                      (now() AT TIME ZONE countries.time_zone)::date AS today,
                      (links.details ->> 'promised_date')::date AS date,
                      projects.name AS project, locations.name AS location, links.code AS link,
                      isps.name AS isp
               FROM links
               JOIN locations ON locations.id = links.location_id
               JOIN projects ON projects.id = locations.project_id
               JOIN countries ON countries.code = locations.country_code
               JOIN isps ON isps.id = links.isp_id
               WHERE links.live_on IS NULL AND links.details ? 'promised_date'
                 AND links.stage IN ('requested', 'feasibility', 'ordered', 'installation',
                                     'noc_check')
           ) AS facts
           WHERE date < today"#
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| row.into_fact(AlertEvent::InstallationLate, String::new()))
        .collect())
}

/// Lists contracts, lock-ins and warranties that end within a year. Records that
/// are over already are left out.
pub async fn ending_dates(conn: &mut PgConnection) -> sqlx::Result<Vec<AlertFact>> {
    let rows = sqlx::query_as!(
        FactRow,
        r#"WITH places AS (
               SELECT links.id AS link_id, links.code AS link, links.details, isps.name AS isp,
                      locations.id AS location_id, locations.name AS location,
                      locations.project_id, countries.time_zone
               FROM links
               JOIN locations ON locations.id = links.location_id
               JOIN countries ON countries.code = locations.country_code
               JOIN isps ON isps.id = links.isp_id
               WHERE links.stage NOT IN ('not_feasible', 'terminated')
           ), dates AS (
               SELECT concat_ws(':', 'link', link_id, field) AS source, project_id, location_id,
                      link_id, time_zone, location, link, isp, what, date
               FROM places, LATERAL (VALUES
                   ('lock_in_end', 'Lock-in', (details ->> 'lock_in_end')::date),
                   ('renewal_date', 'Contract', (details ->> 'renewal_date')::date),
                   -- The last day of a contract of so many months.
                   ('contract', 'Contract', ((details ->> 'contract_start')::date
                       + make_interval(months => least(1200,
                           (details ->> 'contract_months')::numeric)::integer))::date - 1)
               ) AS ends (field, what, date)
               -- With a renewal date, the end of the contract is the same news twice.
               WHERE NOT (field = 'contract' AND details ? 'renewal_date')
               UNION ALL
               SELECT concat_ws(':', 'equipment', link_equipment.id), project_id, location_id,
                      places.link_id, time_zone, location, link, isp,
                      'Warranty of ' || list_options.label,
                      (link_equipment.details ->> 'warranty_end')::date
               FROM link_equipment
               JOIN places ON places.link_id = link_equipment.link_id
               JOIN list_options ON list_options.id = link_equipment.type_id
               WHERE NOT link_equipment.details ? 'returned_on'
               UNION ALL
               SELECT concat_ws(':', 'project', projects.id), projects.id, NULL, NULL,
                      -- A project has no place of its own, so that of a site has to do.
                      coalesce((SELECT countries.time_zone FROM locations
                                JOIN countries ON countries.code = locations.country_code
                                WHERE locations.project_id = projects.id
                                ORDER BY locations.created_at LIMIT 1), 'UTC'),
                      NULL, NULL, NULL, 'Customer contract',
                      (projects.details ->> 'contract_end')::date
               FROM projects WHERE projects.status <> 'closed'
           )
           SELECT concat_ws(':', 'ends', source, date) AS "key!", project_id AS "project_id!",
                  location_id AS "location_id?", link_id AS "link_id?",
                  NULL::uuid AS invoice_id, time_zone AS "time_zone!",
                  (now() AT TIME ZONE time_zone)::date AS "today!", date AS "date!",
                  projects.name AS project, location AS "location?", link AS "link?",
                  isp AS "isp?", what AS "what!"
           FROM dates JOIN projects ON projects.id = dates.project_id
           WHERE date - (now() AT TIME ZONE time_zone)::date BETWEEN 0 AND 366"#
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| row.into_fact(AlertEvent::DateEnding, String::new()))
        .collect())
}

/// Lists issued invoices that are not fully paid.
pub async fn open_invoices(conn: &mut PgConnection) -> sqlx::Result<Vec<AlertFact>> {
    let rows = sqlx::query!(
        r#"SELECT invoices.id, invoices.project_id, projects.name AS project,
                  invoices.number AS "number!", invoices.due_on AS "due_on!", invoices.currency,
                  countries.time_zone,
                  (now() AT TIME ZONE countries.time_zone)::date AS "today!",
                  sums.left_to_pay AS "left_to_pay!"
           FROM invoices
           JOIN projects ON projects.id = invoices.project_id
           JOIN sellers ON sellers.id = invoices.seller_id
           JOIN countries ON countries.code = sellers.country_code
           CROSS JOIN LATERAL (SELECT invoices.net + invoices.tax
               - (SELECT coalesce(sum(amount + withheld), 0)::bigint FROM payments
                  WHERE invoice_id = invoices.id)
               - (SELECT coalesce(sum(credits.net + credits.tax), 0)::bigint
                  FROM invoices AS credits WHERE credits.corrects_id = invoices.id)
               AS left_to_pay) AS sums
           WHERE invoices.kind = 'invoice' AND invoices.number IS NOT NULL
             AND invoices.due_on IS NOT NULL AND sums.left_to_pay > 0"#
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let amount = format!(
                "{} {}.{:02}",
                row.currency,
                row.left_to_pay / 100,
                row.left_to_pay % 100
            );
            let fact = FactRow {
                key: format!("invoice:{}", row.id),
                project_id: row.project_id,
                location_id: None,
                link_id: None,
                invoice_id: Some(row.id),
                time_zone: row.time_zone,
                today: row.today,
                date: row.due_on,
                project: row.project,
                location: None,
                link: None,
                isp: None,
                what: format!("Invoice {}", row.number),
            };
            fact.into_fact(AlertEvent::InvoiceDue, amount)
        })
        .collect())
}
