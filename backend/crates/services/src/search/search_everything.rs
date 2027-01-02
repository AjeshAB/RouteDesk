//! Searching every kind of record at once.

use domain::{
    access::Actor,
    search::{SearchGroup, SearchKind, SearchState, SearchText, sort_groups},
};

use super::scope::{scope_for, searched_keys};
use crate::{AppContext, ServiceResult, shared::load_fields};

/// Matches of each kind when everything is searched.
const HITS_PER_KIND: i64 = 5;
/// Matches when one kind is searched.
const HITS_OF_ONE_KIND: i64 = 50;

/// Finds records that have all the words of `text`, the kind with the best match
/// first. With `only`, finds more of a single kind.
///
/// With a `state` as well, finds only records of that kind that stand there,
/// such as open tickets. The query leaves the others out, so none are missed
/// because they were not among the best matches. Then `text` may be empty, and
/// the newest come first.
///
/// There is no permission to search. Instead, people find exactly what they can
/// open: kinds that are closed to them are skipped, and customers only find what
/// belongs to their own projects.
pub async fn search_everything(
    ctx: &AppContext,
    actor: &Actor,
    text: &str,
    only: Option<SearchKind>,
    state: Option<&str>,
) -> ServiceResult<Vec<SearchGroup>> {
    let state = state
        .map(|state| SearchState::new(only, state))
        .transpose()?;
    let kinds = SearchKind::ALL
        .into_iter()
        .filter(|kind| only.is_none_or(|only| only == *kind) && kind.is_open_to(actor));
    let text = if state.is_some() && text.trim().is_empty() {
        SearchText::nothing()
    } else {
        SearchText::new(text)?
    };
    let limit = only.map_or(HITS_PER_KIND, |_| HITS_OF_ONE_KIND);
    let mut scope = scope_for(actor, &text, limit);
    scope.state = state.map(|state| state.as_str().to_owned());
    let mut groups = Vec::new();
    let mut conn = ctx.pool.acquire().await?;
    for kind in kinds {
        let fields = match kind.record_kind() {
            Some(record) => {
                let fields = load_fields(&mut conn, record).await?;
                Some(if actor.is_customer() {
                    fields.for_customers()
                } else {
                    fields
                })
            }
            None => None,
        };
        scope.detail_keys = fields.as_ref().map(searched_keys).unwrap_or_default();
        let (found, total) = db::search::find(&mut conn, kind, &scope).await?;
        let Some(best) = found.first() else { continue };
        groups.push(SearchGroup {
            kind,
            total,
            rank: best.rank,
            hits: found
                .into_iter()
                .map(|record| record.into_hit(&text, fields.as_ref()))
                .collect(),
        });
    }
    sort_groups(&mut groups);
    Ok(groups)
}
