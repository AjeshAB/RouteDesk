//! What every query of the search has in common.

use std::collections::BTreeMap;

use domain::search::{FoundRecord, SearchTarget};
use sqlx::types::Json;
use uuid::Uuid;

use crate::stored::parse_stored;

/// Facts of a record by key.
pub(super) type Facts = Json<BTreeMap<String, String>>;

/// A match of any kind.
pub(super) struct FoundRow {
    pub id: Uuid,
    pub page: String,
    pub page_id: Uuid,
    pub title: String,
    pub code: Option<String>,
    pub context: Option<String>,
    pub status: Option<String>,
    pub facts: Facts,
    pub details: Facts,
    pub rank: i32,
    pub total: i64,
}

impl TryFrom<FoundRow> for FoundRecord {
    type Error = sqlx::Error;

    fn try_from(row: FoundRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            target: SearchTarget {
                page: parse_stored(&row.page)?,
                id: row.page_id,
            },
            title: row.title,
            code: row.code,
            context: row.context,
            status: row.status,
            facts: row.facts.0,
            details: row.details.0,
            rank: row.rank,
        })
    }
}

/// Searches the records that a query returns.
///
/// The query has to return these columns:
///
/// - `id`, `title`, `code`, `context`, `status`: what people see
/// - `page`, `page_id`: the page to open
/// - `project_id`: the project it belongs to. Customers find nothing without one.
/// - `fact_keys`, `fact_values`: names and values of other facts to search, in
///   the same order. Customers can read them, so leave out what is internal if
///   `$4`, the customer, is not null.
/// - `details`: its optional details. Those a person must not see are left out
///   here.
/// - `created_at`: when it was added, for the order
///
/// It can use `$4`, and further values from `$8` on.
macro_rules! find_records {
    ($conn:expr, $scope:expr, $records:literal $(, $value:expr)*) => {{
        let scope: &$crate::search::SearchScope = $scope;
        sqlx::query_as!(
            $crate::search::found_query::FoundRow,
            "WITH records AS (" + $records + r#"),
             allowed AS (
                 SELECT *, concat_ws(
                     -- A line for each value, so that two never read as one.
                     E'\n', code, title, context, array_to_string(fact_values, E'\n'),
                     (SELECT string_agg(value, E'\n') FROM jsonb_each_text(details)
                      WHERE key = ANY ($6::text[]))) AS searched
                 FROM records
                 WHERE page = ANY ($5::text[])
                   AND ($4::uuid IS NULL OR EXISTS (
                        SELECT 1 FROM user_projects
                        WHERE user_id = $4 AND project_id = records.project_id))
             ),
             matching AS (
                 SELECT *, CASE
                     WHEN code ILIKE $2 OR title ILIKE $2 THEN 0
                     WHEN code ILIKE $2 || '%' OR title ILIKE $2 || '%' THEN 1
                     WHEN title ILIKE '%' || $2 || '%' THEN 2
                     WHEN concat_ws(' ', code, title, context) ILIKE ALL ($1::text[]) THEN 3
                     ELSE 4
                 END AS rank
                 FROM allowed
                 WHERE CASE WHEN $7::boolean
                            THEN concat_ws(E'\n', searched, translate(searched, ' -():', ''))
                            ELSE searched
                       END ILIKE ALL ($1::text[])
             ),
             best AS (
                 SELECT *, count(*) OVER () AS total FROM matching
                 ORDER BY rank, created_at DESC, id
                 LIMIT $3
             )
             SELECT id AS "id!", page AS "page!", page_id AS "page_id!", title AS "title!",
                    code AS "code?", context AS "context?", status AS "status?",
                    coalesce(jsonb_strip_nulls(jsonb_object(fact_keys, fact_values)), '{}')
                        AS "facts!: crate::search::found_query::Facts",
                    coalesce((SELECT jsonb_object_agg(key, value) FROM jsonb_each_text(details)
                              WHERE key = ANY ($6::text[])), '{}')
                        AS "details!: crate::search::found_query::Facts",
                    rank AS "rank!", total AS "total!"
             FROM best
             ORDER BY rank, created_at DESC, id"#,
            &scope.words,
            scope.phrase,
            scope.limit,
            scope.visible_to,
            &scope.pages,
            &scope.detail_keys,
            scope.ignores_separators
            $(, $value)*
        )
        .fetch_all($conn)
        .await
    }};
}

pub(super) use find_records;
