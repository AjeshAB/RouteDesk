//! What to look for, and for whom.

use uuid::Uuid;

/// What a search may return. The service fills it in from the person's
/// permissions.
#[derive(Debug, Clone, Default)]
pub struct SearchScope {
    /// A `LIKE` pattern for each word. All of them have to match.
    pub words: Vec<String>,
    /// The whole text as a `LIKE` pattern, for the order.
    pub phrase: String,
    /// Whether to look at values without their separators as well.
    pub ignores_separators: bool,
    /// Only records that stand here, in the stored form: the stage of a link,
    /// the group of a ticket's status, or the status of a project or location.
    /// The queries of other kinds do not look at it.
    pub state: Option<String>,
    /// Most records to return.
    pub limit: i64,
    /// Limits the search to the projects of this customer login.
    pub visible_to: Option<Uuid>,
    /// The pages that the person can open, in their stored form.
    pub pages: Vec<String>,
    /// The optional details that the person gets to see, by key.
    pub detail_keys: Vec<String>,
    /// Who the files may be for, in the stored form.
    pub audiences: Vec<String>,
    /// The sides of charges that the person sees, in the stored form.
    pub charge_sides: Vec<String>,
    /// The kinds of expenses that the person sees, in the stored form.
    pub expense_kinds: Vec<String>,
}
